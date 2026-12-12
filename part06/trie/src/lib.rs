use std::{char, collections::HashMap};

#[derive(Debug, Default)]
pub struct TrieNode {
    children: HashMap<char, TrieNode>,
    // 이 노드에서 끝나는 단어가 있는가
    is_end: bool,
}

pub struct Trie {
    root: TrieNode,
}

impl Trie {
    pub fn new() -> Self {
        Self {
            root: TrieNode::default(),
        }
    }

    pub fn insert(&mut self, word: &str) {
        let mut current = &mut self.root;
        for ch in word.chars() {
            current = current.children.entry(ch).or_default();
        }
        current.is_end = true;
    }

    pub fn search(&self, word: &str) -> bool {
        let mut current = &self.root;

        for ch in word.chars() {
            match current.children.get(&ch) {
                Some(node) => current = node,
                None => return false,
            }
        }

        current.is_end
    }

    pub fn starts_with(&self, prefix: &str) -> bool {
        let mut current = &self.root;

        for ch in prefix.chars() {
            match current.children.get(&ch) {
                Some(node) => current = node,
                None => return false,
            }
        }
        // 경로가 존재하면 접두사 매칭 성공
        true
    }

    pub fn autocomplete(&self, prefix: &str) -> Vec<String> {
        let mut current = &self.root;

        // 접두사 끝 노드 찾기
        for ch in prefix.chars() {
            match current.children.get(&ch) {
                Some(node) => current = node,
                None => return Vec::new(),
            }
        }

        // 접두사 끝 노드부터 DFS로 모든 단어 찾기
        let mut results = Vec::new();
        let mut current_word = prefix.to_string();
        Self::collect_words(current, &mut current_word, &mut results);

        results
    }

    fn collect_words(node: &TrieNode, current: &mut String, results: &mut Vec<String>) {
        if node.is_end {
            results.push(current.clone());
        }

        // 자식을 정렬한 순서로 방문
        let mut children = node.children.iter().collect::<Vec<_>>();
        children.sort_by_key(|(ch, _)| *ch);

        for (ch, child) in children {
            current.push(*ch);
            Self::collect_words(child, current, results);
            current.pop();
        }
    }

    pub fn delete(&mut self, word: &str) {
        Self::delete_node(&mut self.root, word.chars().collect::<Vec<_>>().as_slice());
    }

    /// 반환값: 이 노드를 부모에서 제거해도 되면 [true]
    fn delete_node(node: &mut TrieNode, chars: &[char]) -> bool {
        if chars.is_empty() {
            // 단어 끝에 도달
            node.is_end = false;
            return node.children.is_empty();
        }

        let ch = chars[0];
        if let Some(child) = node.children.get_mut(&ch) {
            let should_remove = Self::delete_node(child, &chars[1..]);
            if should_remove {
                node.children.remove(&ch);
            }
        }

        // 이 노드를 제거해도 되는 조건
        // is_end도 아니고 자식도 없을 때
        !node.is_end && node.children.is_empty()
    }
}
