//! The dictionary arranged for searching letter by letter.

use std::collections::{BTreeSet, HashMap};

use niyeay_dictionary::{Dictionary, OwnWord, Pick, SpellingKind};

use crate::{Weights, language::Language};

/// How many completions are remembered for every beginning of a word.
const COMPLETIONS_PER_NODE: usize = 8;

pub(crate) type NodeId = u32;
pub(crate) type WordId = u32;

pub(crate) const ROOT: NodeId = 0;

/// One beginning shared by known spellings, such as `kn` in `knhom`.
#[derive(Debug, Default)]
pub(crate) struct Node {
    children: Vec<(u8, NodeId)>,
    /// Words with a spelling that ends here, and the cost of that spelling.
    pub words: Vec<(WordId, f32)>,
    /// The cheapest words further down, with the cost of completing them.
    pub completions: Vec<(WordId, f32)>,
}

/// Known letters that may stand in for typed ones.
#[derive(Debug)]
pub(crate) struct Replacement {
    pub known: Vec<u8>,
    pub cost: f32,
}

#[derive(Debug)]
pub(crate) struct Index {
    nodes: Vec<Node>,
    /// Khmer words by id.
    pub khmer: Vec<String>,
    pub language: Language,
    ids: HashMap<String, WordId>,
    replacements: HashMap<Vec<u8>, Vec<Replacement>>,
    own: OwnEntries,
}

/// What the user's own words and the corrections added to the index, so that it
/// can be taken out again. Building the whole index takes too long for every change.
#[derive(Debug, Default)]
struct OwnEntries {
    /// Where an own spelling ends, with its words in the user's order.
    words: HashMap<NodeId, Vec<WordId>>,
    /// How many words were added to a node, own ones and corrections.
    added: HashMap<NodeId, usize>,
    /// Nodes that got a new child, in the order in which that happened.
    new_children: Vec<NodeId>,
    /// All nodes from the root to the end of each added spelling.
    path: BTreeSet<NodeId>,
    /// How many nodes and words the dictionary itself has.
    dictionary_nodes: usize,
    dictionary_words: usize,
}

impl Index {
    pub fn new(dictionary: &Dictionary, weights: &Weights) -> Self {
        let ids: HashMap<&str, WordId> = dictionary
            .words()
            .iter()
            .zip(0..)
            .map(|(word, id)| (word.khmer.as_str(), id))
            .collect();

        let mut replacements: HashMap<Vec<u8>, Vec<Replacement>> = HashMap::new();
        for rule in dictionary.rules() {
            replacements
                .entry(rule.typed.clone().into_bytes())
                .or_default()
                .push(Replacement {
                    known: rule.known.clone().into_bytes(),
                    cost: rule.cost,
                });
        }

        let mut index = Self {
            nodes: vec![Node::default()],
            khmer: dictionary.words().iter().map(|w| w.khmer.clone()).collect(),
            language: Language::new(dictionary, &ids, weights),
            ids: ids
                .iter()
                .map(|(&word, &id)| (word.to_owned(), id))
                .collect(),
            replacements,
            own: OwnEntries::default(),
        };
        for spelling in dictionary.spellings() {
            // The dictionary guarantees that every spelling has its word.
            if let Some(&word) = ids.get(spelling.khmer.as_str()) {
                let is_guess = spelling.kind == SpellingKind::Guess;
                let cost = if is_guess { weights.guess } else { 0.0 };
                index.insert(spelling.latin.as_bytes(), word, cost);
            }
        }
        for id in (0..index.nodes.len()).rev() {
            index.fill_completions(id, weights);
        }
        index.own.dictionary_nodes = index.nodes.len();
        index.own.dictionary_words = index.khmer.len();
        index
    }

    /// Replaces the user's own words, and the corrections, which become usual
    /// spellings. Only touches the parts of the index that they need.
    pub fn set_added_words<'a>(
        &mut self,
        own: &[OwnWord],
        corrected: impl Iterator<Item = &'a Pick>,
        weights: &Weights,
    ) {
        let mut changed = self.remove_own_words();
        for word in corrected.filter(|word| !word.keeps_letters()) {
            let id = self.own_word_id(word.text());
            self.insert_added(word.latin().as_bytes(), &[id]);
        }
        for word in own {
            let ids: Vec<WordId> = word.khmer().iter().map(|k| self.own_word_id(k)).collect();
            let node = self.insert_added(word.latin().as_bytes(), &ids);
            self.own.words.entry(node).or_default().extend(ids);
        }
        changed.extend(&self.own.path);
        // Children have higher ids, so they are finished before their parent.
        for id in changed.into_iter().rev() {
            self.fill_completions(id as usize, weights);
        }
    }

    /// Whether the user added words for exactly these letters.
    pub fn has_own_words(&self, letters: &[u8]) -> bool {
        let node = self.walk(ROOT, letters);
        node.is_some_and(|node| !self.own_words(node).is_empty())
    }

    /// The words that the user wants for exactly the letters that lead here.
    pub fn own_words(&self, node: NodeId) -> &[WordId] {
        self.own.words.get(&node).map_or(&[], Vec::as_slice)
    }

    /// Restores the index of the dictionary, except for the completions of the
    /// returned nodes.
    fn remove_own_words(&mut self) -> BTreeSet<NodeId> {
        let own = std::mem::take(&mut self.own);
        for (node, count) in &own.added {
            let known = &mut self.nodes[*node as usize].words;
            known.truncate(known.len() - count);
        }
        for node in own.new_children.iter().rev() {
            self.nodes[*node as usize].children.pop();
        }
        self.nodes.truncate(own.dictionary_nodes);
        for khmer in self.khmer.drain(own.dictionary_words..) {
            self.ids.remove(&khmer);
        }
        self.language.truncate(own.dictionary_words);

        self.own.dictionary_nodes = own.dictionary_nodes;
        self.own.dictionary_words = own.dictionary_words;
        let mut path = own.path;
        path.retain(|&node| (node as usize) < own.dictionary_nodes);
        path
    }

    /// Finds a Khmer text or makes it known as a word.
    fn own_word_id(&mut self, khmer: &str) -> WordId {
        self.word_id(khmer).unwrap_or_else(|| {
            let id = WordId::try_from(self.khmer.len()).expect("fewer than 2^32 words");
            self.khmer.push(khmer.to_owned());
            self.ids.insert(khmer.to_owned(), id);
            self.language.add_own_word();
            id
        })
    }

    /// Adds a spelling and returns where it ends. Its words can then also be
    /// completed, joined and found with typing mistakes, like those of the
    /// dictionary.
    fn insert_added(&mut self, letters: &[u8], words: &[WordId]) -> NodeId {
        let mut node = ROOT;
        self.own.path.insert(node);
        for &letter in letters {
            node = self.child(node, letter).unwrap_or_else(|| {
                self.own.new_children.push(node);
                self.add_child(node, letter)
            });
            self.own.path.insert(node);
        }
        let known = &mut self.nodes[node as usize].words;
        known.extend(words.iter().map(|&word| (word, 0.0)));
        *self.own.added.entry(node).or_default() += words.len();
        node
    }

    pub fn word_id(&self, khmer: &str) -> Option<WordId> {
        self.ids.get(khmer).copied()
    }

    /// False for words that only the user or a correction added.
    pub fn is_in_dictionary(&self, khmer: &str) -> bool {
        let id = self.word_id(khmer);
        id.is_some_and(|id| (id as usize) < self.own.dictionary_words)
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn children(&self, id: NodeId) -> &[(u8, NodeId)] {
        &self.node(id).children
    }

    /// Follows `letters` down from a node.
    pub fn walk(&self, from: NodeId, letters: &[u8]) -> Option<NodeId> {
        letters
            .iter()
            .try_fold(from, |node, &letter| self.child(node, letter))
    }

    fn child(&self, node: NodeId, letter: u8) -> Option<NodeId> {
        let mut children = self.children(node).iter();
        children
            .find(|(child, _)| *child == letter)
            .map(|&(_, id)| id)
    }

    /// The new node has a higher id than all others.
    fn add_child(&mut self, node: NodeId, letter: u8) -> NodeId {
        let id = NodeId::try_from(self.nodes.len()).expect("fewer than 2^32 nodes");
        self.nodes.push(Node::default());
        self.nodes[node as usize].children.push((letter, id));
        id
    }

    pub fn replacements(&self, typed: &[u8]) -> &[Replacement] {
        self.replacements.get(typed).map_or(&[], Vec::as_slice)
    }

    fn insert(&mut self, letters: &[u8], word: WordId, cost: f32) {
        let mut node = ROOT;
        for &letter in letters {
            node = self
                .child(node, letter)
                .unwrap_or_else(|| self.add_child(node, letter));
        }
        self.nodes[node as usize].words.push((word, cost));
    }

    /// Finds the completions of one node. Those of its children must be right
    /// already. Children always have higher ids than their parent, so going
    /// backwards finishes every child first.
    fn fill_completions(&mut self, id: usize, weights: &Weights) {
        let mut best: HashMap<WordId, f32> = HashMap::new();
        for &(_, child) in &self.nodes[id].children {
            let child = self.node(child);
            let ending = child
                .words
                .iter()
                .map(|&(w, extra)| (w, extra + self.language.cost_alone(w)));
            for (word, cost) in ending.chain(child.completions.iter().copied()) {
                let cost = cost + weights.missing_letter;
                let known = best.entry(word).or_insert(cost);
                *known = known.min(cost);
            }
        }
        let mut best: Vec<(WordId, f32)> = best.into_iter().collect();
        best.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        best.truncate(COMPLETIONS_PER_NODE);
        self.nodes[id].completions = best;
    }
}
