/// 배열 기반 최소 힙
#[derive(Debug)]
pub struct MinHeap<T: Ord> {
    data: Vec<T>,
}

impl<T: Ord> MinHeap<T> {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// 최솟값 참조 (꺼내지 않음)
    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    /// 삽입: 끝에 추가 후 shift_up
    pub fn push(&mut self, val: T) {
        self.data.push(val);
        let last = self.data.iter().len() - 1;
        self.shift_up(last)
    }

    /// 제거: 루트와 마지막 원소 교환 후 shift_down
    pub fn pop(&mut self) -> Option<T> {
        if self.data.is_empty() {
            return None;
        }
        let last = self.data.len() - 1;
        self.data.swap(0, last);
        let min = self.data.pop();
        if !self.data.is_empty() {
            self.shift_down(0);
        }

        min
    }

    /// 인덱스 `i`의 원소를 부모와 비교하며 위로 올린다.
    fn shift_up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = (i - 1) / 2;
            if self.data[i] < self.data[parent] {
                self.data.swap(i, parent);
                i = parent;
            } else {
                break;
            }
        }
    }

    /// 인덱스 `i`의 원소를 자식과 비교하며 아래로 내린다.
    fn shift_down(&mut self, mut i: usize) {
        let n = self.data.len();
        loop {
            let left = 2 * i + 1;
            let right = 2 * i + 2;
            let mut smallest = i;

            if left < n && self.data[left] < self.data[smallest] {
                smallest = left;
            }
            if right < n && self.data[right] < self.data[smallest] {
                smallest = right;
            }

            if smallest == i {
                // 이미 올바른 위치
                break;
            }
            self.data.swap(i, smallest);
            i = smallest;
        }
    }
}

impl<T: Ord> Default for MinHeap<T> {
    fn default() -> Self {
        MinHeap::new()
    }
}

impl<T: Ord> MinHeap<T> {
    /// 기존 [Vec]에서 힙을 O(n)에 만든다.
    pub fn from_vec(data: Vec<T>) -> Self {
        let mut heap = MinHeap { data };
        if heap.data.len() <= 1 {
            return heap;
        }

        // 마지막 내부 보드(leaf가 아닌 노드)루터 루트까지 shift_down
        let last_internal = (heap.data.len() - 2) / 2;
        for i in (0..=last_internal).rev() {
            heap.shift_down(i);
        }

        heap
    }
}

#[cfg(test)]
mod tests {
    use crate::MinHeap;

    #[test]
    fn min_heap_basic() {
        let mut heap = MinHeap::new();
        heap.push(5);
        heap.push(3);
        heap.push(8);
        heap.push(1);
        heap.push(4);

        assert_eq!(heap.peek(), Some(&1));
        assert_eq!(heap.pop(), Some(1));
        assert_eq!(heap.pop(), Some(3));
        assert_eq!(heap.pop(), Some(4));
        assert_eq!(heap.pop(), Some(5));
        assert_eq!(heap.pop(), Some(8));
        assert_eq!(heap.pop(), None);
    }

    #[test]
    fn from_vec() {
        let v = vec![9, 4, 7, 2, 5, 1, 6, 3, 8];
        let mut heap = MinHeap::from_vec(v);
        let mut sorted = Vec::new();
        while let Some(v) = heap.pop() {
            sorted.push(v);
        }
        assert_eq!(sorted, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }
}
