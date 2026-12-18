pub struct MatrixGraph {
    /// u -> v로 가는 엣지가 존재할 경우
    ///  matrix[u][v] = Some(weight)
    matrix: Vec<Vec<Option<u64>>>,
    vertex_count: usize,
}

impl MatrixGraph {
    pub fn new(vertex_count: usize) -> Self {
        Self {
            matrix: vec![vec![None; vertex_count]; vertex_count],
            vertex_count,
        }
    }

    pub fn add_edge(&mut self, u: usize, v: usize, w: u64) {
        self.matrix[u][v] = Some(w);
    }

    pub fn add_undirected_edge(&mut self, u: usize, v: usize, w: u64) {
        self.add_edge(u, v, w);
        self.add_edge(v, u, w);
    }

    /// 간선의 존재 여부를 O(1)에 확인한다.
    pub fn has_edge(&self, u: usize, v: usize) -> bool {
        self.matrix[u][v].is_some()
    }

    /// 간선 가중치를 O(1)에 반환한다.
    pub fn weight(&self, u: usize, v: usize) -> Option<u64> {
        self.matrix[u][v]
    }
}
