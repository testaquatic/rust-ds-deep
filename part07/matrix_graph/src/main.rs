use matrix_graph::MatrixGraph;

fn main() {
    let mut g = MatrixGraph::new(4);
    g.add_undirected_edge(0, 1, 10);
    g.add_undirected_edge(1, 2, 20);
    g.add_undirected_edge(2, 3, 30);

    println!("0 -> 1 간선 존재: {}", g.has_edge(0, 1));
    println!("0 -> 2 간선 존재: {}", g.has_edge(0, 2));
    println!("0 -> 1 가중치: {:?}", g.weight(0, 1));
}
