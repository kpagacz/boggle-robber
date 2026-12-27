//! Reads the dictionary trie made by build.rs, straight from the binary

use crate::edge::{LAST, LETTER, NODE_SHIFT, WORD};

static EDGES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/trie.bin"));
static ALPHABET: &str = include_str!(concat!(env!("OUT_DIR"), "/alphabet.txt"));

fn read(index: u32) -> u32 {
    let start = index as usize * 4;
    u32::from_le_bytes(EDGES[start..start + 4].try_into().unwrap())
}

/// A prefix of some words
#[derive(Clone, Copy)]
pub struct Node(u32);

pub struct Edge {
    pub is_word: bool,
    pub node: Node,
}

impl Node {
    pub fn root() -> Self {
        Node(read(0))
    }

    fn edges(self) -> impl Iterator<Item = u32> {
        let mut next = (self.0 != 0).then_some(self.0);
        std::iter::from_fn(move || {
            let index = next?;
            let edge = read(index);
            next = (edge & LAST == 0).then_some(index + 1);
            Some(edge)
        })
    }

    /// Follows a letter, given as its position in the alphabet
    pub fn child(self, letter: u8) -> Option<Edge> {
        self.edges()
            .find(|edge| edge & LETTER == u32::from(letter))
            .map(|edge| Edge {
                is_word: edge & WORD != 0,
                node: Node(edge >> NODE_SHIFT),
            })
    }
}

/// `None` if no word has this letter
pub fn position(letter: char) -> Option<u8> {
    ALPHABET.chars().position(|c| c == letter).map(|i| i as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect(node: Node, alphabet: &[char], current: &mut String, words: &mut Vec<String>) {
        for edge in node.edges() {
            current.push(alphabet[(edge & LETTER) as usize]);
            if edge & WORD != 0 {
                words.push(current.clone());
            }
            collect(Node(edge >> NODE_SHIFT), alphabet, current, words);
            current.pop();
        }
    }

    #[test]
    fn trie_has_exactly_the_words_from_the_dictionary() {
        let mut expected: Vec<&str> = include_str!("./rsc/slowa.txt").lines().collect();
        expected.sort_unstable();
        expected.dedup();

        let alphabet: Vec<char> = ALPHABET.chars().collect();
        let mut words = vec![];
        collect(Node::root(), &alphabet, &mut String::new(), &mut words);

        // Not assert_eq, which would print millions of words
        assert_eq!(words.len(), expected.len());
        assert!(words == expected);
    }
}
