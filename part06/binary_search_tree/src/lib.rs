use std::cmp;

type Tree<T> = Option<Box<Node<T>>>;

pub struct Node<T: Ord> {
    value: T,
    left: Tree<T>,
    right: Tree<T>,
}

pub struct BinarySearchTree<T: Ord> {
    root: Tree<T>,
}

impl<T: Ord> BinarySearchTree<T> {
    pub fn new() -> Self {
        Self { root: None }
    }

    pub fn insert(&mut self, value: T) {
        Self::insert_node(&mut self.root, value);
    }

    fn insert_node(tree: &mut Tree<T>, value: T) {
        match tree {
            None => {
                *tree = Some(Box::new(Node {
                    value,
                    left: None,
                    right: None,
                }))
            }
            Some(node) => {
                if value < node.value {
                    Self::insert_node(&mut node.left, value);
                } else if value > node.value {
                    Self::insert_node(&mut node.right, value);
                }
                // 이미 같은 값이 있으면 무시(중복 허용 않음)
            }
        }
    }

    pub fn contains(&self, value: &T) -> bool {
        Self::search_node(&self.root, value)
    }

    fn search_node(tree: &Tree<T>, value: &T) -> bool {
        match tree {
            None => false,
            Some(node) => match value.cmp(&node.value) {
                cmp::Ordering::Less => Self::search_node(&node.left, value),
                cmp::Ordering::Greater => Self::search_node(&node.right, value),
                cmp::Ordering::Equal => true,
            },
        }
    }

    pub fn delete(&mut self, value: &T) {
        Self::delete_node(&mut self.root, value);
    }

    fn delete_node(tree: &mut Tree<T>, value: &T) {
        if let Some(node) = tree {
            match value.cmp(&node.value) {
                cmp::Ordering::Less => Self::delete_node(&mut node.left, value),
                cmp::Ordering::Greater => Self::delete_node(&mut node.right, value),
                // 삭제할 노드를 찾았을 때
                cmp::Ordering::Equal => {
                    *tree = match (node.left.take(), node.right.take()) {
                        // 리프
                        (None, None) => None,
                        // 왼쪽만
                        (left, None) => left,
                        // 오른쪽만
                        (None, right) => right,
                        // 자식 둘다 있을 경우
                        (Some(left), Some(right)) => {
                            // 오른쪽 서브트리의 최소값으로 대체
                            let (new_right, min_val) = Self::take_min(right);
                            Some(Box::new(Node {
                                value: min_val,
                                left: Some(left),
                                right: new_right,
                            }))
                        }
                    }
                }
            }
        }
    }

    fn take_min(mut node: Box<Node<T>>) -> (Tree<T>, T) {
        if node.left.is_none() {
            (node.right.take(), node.value)
        } else {
            let (new_left, min_val) = Self::take_min(node.left.take().unwrap());
            node.left = new_left;

            (Some(node), min_val)
        }
    }

    pub fn min(&self) -> Option<&T> {
        let mut current = self.root.as_ref()?;
        while let Some(left) = current.left.as_ref() {
            current = left;
        }

        Some(&current.value)
    }

    pub fn max(&self) -> Option<&T> {
        let mut current = self.root.as_ref()?;
        while let Some(right) = current.right.as_ref() {
            current = right;
        }

        Some(&current.value)
    }
}

impl<T: Ord> Default for BinarySearchTree<T> {
    fn default() -> Self {
        Self::new()
    }
}
