use crate::trie::{self, Node};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::LazyLock;

const NEIGHBOURS: [(usize, usize); 8] = [
    (usize::MAX, usize::MAX),
    (usize::MAX, 0),
    (usize::MAX, 1),
    (0, usize::MAX),
    (0, 1),
    (1, usize::MAX),
    (1, 0),
    (1, 1),
];
static CHARS_ORDER: LazyLock<HashMap<char, i32>> =
    LazyLock::new(|| HashMap::from_iter(("aąbcćdeęfghijklłmnńoópqrsśtuvwxyzźż".chars()).zip(1..)));

#[derive(Debug, Serialize, Deserialize)]
pub struct Board {
    board: [[char; 4]; 4],
}

impl FromStr for Board {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut board = s.chars();

        let mut ans = [['0'; 4]; 4];
        for x in 0..4 {
            for y in 0..4 {
                ans[x][y] = board.next().ok_or("Not enough letters in the boggle")?;
            }
        }
        Ok(Board { board: ans })
    }
}

impl Board {
    pub fn good_words(&self) -> Vec<String> {
        /// `node` is where `current` leads in the trie. Squares that are already
        /// used, or whose letter isn't in any word, are `None` in `letters`.
        fn rec(
            current: &mut String,
            node: Node,
            x: usize,
            y: usize,
            words: &mut Vec<String>,
            board: &[[char; 4]; 4],
            letters: &mut [[Option<u8>; 4]; 4],
        ) {
            let Some(letter) = letters[x][y] else { return };
            // No words start like this, so there's no point in going further
            let Some(edge) = node.child(letter) else {
                return;
            };
            current.push(board[x][y]);
            if edge.is_word {
                words.push(current.clone());
            }
            letters[x][y] = None;
            NEIGHBOURS.into_iter().for_each(|(dx, dy)| {
                let new_x = x.wrapping_add(dx);
                let new_y = y.wrapping_add(dy);
                if new_x < 4 && new_y < 4 {
                    rec(current, edge.node, new_x, new_y, words, board, letters);
                }
            });
            letters[x][y] = Some(letter);
            current.pop();
        }

        let mut answer = vec![];
        let mut letters = self.board.map(|row| row.map(trie::position));
        for x in 0..4 {
            for y in 0..4 {
                rec(
                    &mut String::new(),
                    Node::root(),
                    x,
                    y,
                    &mut answer,
                    &self.board,
                    &mut letters,
                );
            }
        }
        answer.retain(|word| word.chars().count() > 2);
        answer.sort_unstable();
        answer.dedup();
        answer.sort_by_cached_key(|word| {
            (
                -(word.chars().count() as i32),
                word.chars()
                    // Letters missing from CHARS_ORDER go last
                    .map(|letter| CHARS_ORDER.get(&letter).copied().unwrap_or(i32::MAX))
                    .collect::<Vec<i32>>(),
            )
        });

        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialize_from_json() {
        let board = r#"{"board":[["a","b","c","d"],["a","b","c","d"],["a","b","c","d"],["a","b","c","d"]]}"#;
        let deserialized = serde_json::from_str::<Board>(board).unwrap();

        assert_eq!(deserialized.board[0][0], 'a');
    }

    #[test]
    fn good_words() {
        let board = r#"{"board":[["a","b","c","d"],["a","b","c","d"],["a","b","c","d"],["a","b","c","d"]]}"#;
        let deserialized = serde_json::from_str::<Board>(board).unwrap();

        let ans = deserialized.good_words();
        assert_eq!(ans, vec!["abba", "baba", "aaa", "bab"])
    }

    #[test]
    fn two_letter_words_with_polish_letters_are_filtered_out() {
        // "że" is in the dictionary and is 3 bytes long, but only 2 letters
        let z = Node::root().child(trie::position('ż').unwrap()).unwrap();
        assert!(z.node.child(trie::position('e').unwrap()).unwrap().is_word);
        let board = Board::from_str("żexxxxxxxxxxxxxx").unwrap();

        assert_eq!(board.good_words(), Vec::<String>::new());
    }

    #[test]
    fn words_with_q_do_not_crash() {
        let board = Board::from_str("bouteuqixxxxxxxx").unwrap();

        assert!(board.good_words().contains(&"boutique".to_string()));
    }

    #[test]
    fn words_longer_than_their_prefix_words_are_found() {
        // "kot" is a word and a prefix of "kotara"
        let board = Board::from_str("kotaxxarxxxxxxxx").unwrap();
        let words = board.good_words();

        assert!(words.contains(&"kot".to_string()));
        assert!(words.contains(&"kotara".to_string()));
    }

    #[test]
    fn too_short_boards_are_rejected() {
        assert!(Board::from_str("abc").is_err());
    }
}
