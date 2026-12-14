pub struct SegmentTree {
    tree: Vec<i64>,
    n: usize,
}

impl SegmentTree {
    pub fn new(data: &[i64]) -> Self {
        let n = data.len();
        let mut tree = vec![0; 4 * n];
        if n > 0 {
            Self::build(&mut tree, data, 1, 0, n - 1);
        }

        SegmentTree { tree, n }
    }

    pub fn build(tree: &mut Vec<i64>, data: &[i64], node: usize, start: usize, end: usize) {
        if start == end {
            tree[node] = data[start];
        } else {
            let mid = (start + end) / 2;
            Self::build(tree, data, 2 * node, start, mid);
            Self::build(tree, data, 2 * node + 1, mid + 1, end);
            tree[node] = tree[2 * node] + tree[2 * node + 1];
        }
    }

    pub fn query(&self, l: usize, r: usize) -> i64 {
        self.query_node(1, 0, self.n - 1, l, r)
    }

    pub fn query_node(&self, node: usize, start: usize, end: usize, l: usize, r: usize) -> i64 {
        if r < start || end < l {
            // 쿼리 구간과 완전히 겹치지 않음
            return 0;
        }
        if l <= start && end <= r {
            // 현재 구간이 쿼리 구간에 완전히 포함됨
            // 이 노드 값 사용
            return self.tree[node];
        }

        // 부분적으로 겹침
        // 왼쪽 오른쪽 자식을 재귀 탐색
        let mid = (start + end) / 2;
        let left = self.query_node(2 * node, start, mid, l, r);
        let right = self.query_node(2 * node + 1, mid + 1, end, l, r);

        left + right
    }

    pub fn update(&mut self, idx: usize, value: i64) {
        self.update_node(1, 0, self.n - 1, idx, value);
    }

    fn update_node(&mut self, node: usize, start: usize, end: usize, idx: usize, value: i64) {
        if start == end {
            // 리프 노드
            self.tree[node] = value;

            return;
        }

        // 내부 노드
        let mid = (start + end) / 2;
        if idx <= mid {
            // 왼쪽 자식 재귀 호출
            self.update_node(2 * node, start, mid, idx, value);
        } else {
            // 오른쪽 자식 재귀 호출
            self.update_node(2 * node + 1, mid + 1, end, idx, value);
        }

        // 자식 노드 업데이트 후 부모 노드 값 갱신
        self.tree[node] = self.tree[2 * node] + self.tree[2 * node + 1];
    }
}
