//! Turns the dictionary into a trie at compile time. Equal subtrees are stored
//! once, so words share their endings as well as their beginnings, which makes
//! it many times smaller than the list of words.

#[path = "src/edge.rs"]
mod edge;

use edge::{LAST, LETTER, NODE_SHIFT, WORD};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::{env, fs};

const WORDS: &str = "src/rsc/slowa.txt";

struct Builder {
    edges: Vec<u32>,
    /// Nodes that are already in `edges`
    known: HashMap<Vec<u32>, u32>,
    /// Edges of the nodes on the path of the current word, from the root down
    open: Vec<Vec<u32>>,
    /// Letters of the current word, and whether a word ends there
    path: Vec<(u32, bool)>,
}

impl Builder {
    fn store(&mut self, mut node: Vec<u32>) -> u32 {
        let Some(last) = node.last_mut() else {
            return 0;
        };
        *last |= LAST;
        if let Some(&index) = self.known.get(&node) {
            return index;
        }
        let index = self.edges.len() as u32;
        assert!(index < 1 << (32 - NODE_SHIFT), "too many edges");
        self.edges.extend(&node);
        self.known.insert(node, index);
        index
    }

    /// Stores the nodes of the current word that are deeper than `depth`
    fn close(&mut self, depth: usize) {
        while self.path.len() > depth {
            let node = self.open.pop().unwrap();
            let node = self.store(node);
            let (letter, is_word) = self.path.pop().unwrap();
            let word = if is_word { WORD } else { 0 };
            let parent = self.open.last_mut().unwrap();
            parent.push(node << NODE_SHIFT | word | letter);
        }
    }

    /// Words have to be added in order
    fn add(&mut self, word: &[u32]) {
        let shared = self
            .path
            .iter()
            .zip(word)
            .take_while(|((a, _), b)| a == *b)
            .count();
        self.close(shared);
        for &letter in &word[shared..] {
            self.path.push((letter, false));
            self.open.push(vec![]);
        }
        if let Some((_, is_word)) = self.path.last_mut() {
            *is_word = true;
        }
    }

    fn finish(mut self) -> Vec<u32> {
        self.close(0);
        let root = self.open.pop().unwrap();
        self.edges[0] = self.store(root);
        self.edges
    }
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/edge.rs");
    println!("cargo::rerun-if-changed={WORDS}");

    let text = fs::read_to_string(WORDS).unwrap();
    let mut words: Vec<&str> = text.lines().collect();
    words.sort_unstable();

    let alphabet: BTreeSet<char> = text.lines().flat_map(str::chars).collect();
    assert!(alphabet.len() <= LETTER as usize + 1, "too many letters");
    let positions: HashMap<char, u32> = alphabet.iter().copied().zip(0..).collect();

    let mut builder = Builder {
        edges: vec![0],
        known: HashMap::new(),
        open: vec![vec![]],
        path: vec![],
    };
    let mut letters = vec![];
    for word in words {
        letters.clear();
        letters.extend(word.chars().map(|c| positions[&c]));
        builder.add(&letters);
    }
    let edges: Vec<u8> = builder
        .finish()
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();

    let out = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&out).join("trie.bin"), edges).unwrap();
    fs::write(
        Path::new(&out).join("alphabet.txt"),
        String::from_iter(alphabet),
    )
    .unwrap();
}
