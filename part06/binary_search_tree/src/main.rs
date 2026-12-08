use binary_search_tree::BinarySearchTree;

fn main() {
    let mut bst = BinarySearchTree::new();

    [5, 3, 7, 1, 4, 6, 8]
        .into_iter()
        .for_each(|x| bst.insert(x));

    println!("contains(4): {}", bst.contains(&4));
    println!("contains(9): {}", bst.contains(&9));
    println!("min: {:?}", bst.min());
    println!("max: {:?}", bst.max());

    bst.delete(&3);
    println!("contains(3) after delete: {}", bst.contains(&3));
    println!("contains(4) after delete: {}", bst.contains(&4));
}
