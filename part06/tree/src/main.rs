use std::collections::VecDeque;

type Tree<T> = Option<Box<Node<T>>>;

#[derive(Debug)]
struct Node<T> {
    value: T,
    left: Tree<T>,
    right: Tree<T>,
}

impl<T> Node<T> {
    fn new(value: T) -> Tree<T> {
        Some(Box::new(Node {
            value,
            left: None,
            right: None,
        }))
    }
}

fn preorder<T: std::fmt::Debug>(tree: &Tree<T>) {
    if let Some(node) = tree {
        print!("{:?} ", node.value);
        preorder(&node.left);
        preorder(&node.right);
    }
}

fn inorder<T: std::fmt::Debug>(tree: &Tree<T>) {
    if let Some(node) = tree {
        inorder(&node.left);
        print!("{:?} ", node.value);
        inorder(&node.right);
    }
}

fn postorder<T: std::fmt::Debug>(tree: &Tree<T>) {
    if let Some(node) = tree {
        postorder(&node.left);
        postorder(&node.right);
        print!("{:?} ", node.value);
    }
}

fn level_order<T: std::fmt::Debug>(root: &Tree<T>) {
    let mut queue = VecDeque::new();
    if let Some(node) = root {
        queue.push_back(node);
    }
    while let Some(node) = queue.pop_front() {
        print!("{:?} ", node.value);
        if let Some(ref l) = node.left {
            queue.push_back(l);
        }
        if let Some(ref r) = node.right {
            queue.push_back(r);
        }
    }
}

fn height<T>(tree: &Tree<T>) -> usize {
    if let Some(node) = tree {
        return 1 + height(&node.left).max(height(&node.right));
    }

    0
}

fn count<T>(tree: &Tree<T>) -> usize {
    if let Some(node) = tree {
        return 1 + count(&node.left) + count(&node.right);
    }

    0
}

fn main() {
    // 1
    // |\
    // 2 3
    // |\
    // 4 5
    let mut root = Node::new(1);
    let mut left = Node::new(2);
    let right = Node::new(3);
    let left_left = Node::new(4);
    let left_right = Node::new(5);
    if let Some(node) = left.as_mut() {
        node.left = left_left;
        node.right = left_right;
    }
    if let Some(node) = root.as_mut() {
        node.left = left;
        node.right = right;
    }

    print!("전위 순회: ");
    preorder(&root);
    println!();

    print!("중위 순회: ");
    inorder(&root);
    println!();

    print!("후위 순회: ");
    postorder(&root);
    println!();

    print!("레벨 순회: ");
    level_order(&root);
    println!();

    println!("높이: {}", height(&root));
    println!("노드 수: {}", count(&root));
}
