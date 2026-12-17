pub struct FenwickTree {
    tree: Vec<i64>,
    n: usize,
}

impl FenwickTree {
    pub fn new(n: usize) -> Self {
        FenwickTree {
            tree: vec![0; n + 1],
            n,
        }
    }

    pub fn from_slice(data: &[i64]) -> Self {
        let mut ft = FenwickTree::new(data.len());
        for (i, val) in data.iter().enumerate() {
            ft.update(i + 1, *val);
        }

        ft
    }

    pub fn update(&mut self, mut idx: usize, delta: i64) {
        while idx <= self.n {
            self.tree[idx] += delta;
            idx += idx & idx.wrapping_neg();
        }
    }

    /// 1부터 `idx`까지의 누적 합
    pub fn prefix_sum(&self, mut idx: usize) -> i64 {
        let mut sum = 0;
        while idx > 0 {
            sum += self.tree[idx];
            // idx -= LSB(idx)
            idx -= idx & idx.wrapping_neg();
        }

        sum
    }

    /// l부터 r까지의 구간 합
    pub fn range_sum(&self, l: usize, r: usize) -> i64 {
        self.prefix_sum(r) - if l > 1 { self.prefix_sum(l - 1) } else { 0 }
    }
}
