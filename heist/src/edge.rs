// How an edge of the trie is packed into a u32. Shared with build.rs.
//
// The edges leaving a node are stored one after another, so a node is just the
// index of its first edge. Node 0 has no edges; its slot holds the root's index.

/// The lowest 8 bits are the letter's position in the alphabet
pub const LETTER: u32 = 0xff;
/// Set if the path up to and including this edge is a word
pub const WORD: u32 = 1 << 8;
/// Set on the last edge of a node
pub const LAST: u32 = 1 << 9;
/// The remaining bits are the node that the edge leads to
pub const NODE_SHIFT: u32 = 10;
