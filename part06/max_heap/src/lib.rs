pub struct MaxHeap<T: Ord> {
    data: Vec<T>,
}

impl<T: Ord> MaxHeap<T> {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn push(&mut self, value: T) {
        self.data.push(value);
        self.sift_up(self.data.len() - 1);
    }

    fn sift_up(&mut self, mut idx: usize) {
        while idx > 0 {
            let parent = (idx - 1) / 2;

            if self.data[parent] >= self.data[idx] {
                break;
            }

            self.data.swap(parent, idx);
            idx = parent;
        }
    }

    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.data.is_empty() {
            return None;
        }

        let last = self.data.len() - 1;
        // 루트의 마지막 교환
        self.data.swap(0, last);
        // 마지막 제거
        let max_val = self.data.pop();

        if !self.data.is_empty() {
            self.sift_down(0);
        }

        max_val
    }

    fn sift_down(&mut self, mut idx: usize) {
        let len = self.data.len();

        loop {
            let left = 2 * idx + 1;
            let right = 2 * idx + 2;

            // 왼쪽, 오른쪽 자식 중 더 큰 것 선택
            let mut largest = idx;
            if left < len && self.data[left] > self.data[largest] {
                largest = left;
            }
            if right < len && self.data[right] > self.data[largest] {
                largest = right;
            }

            if largest == idx {
                // 이미 힙 속성 만족
                break;
            }

            self.data.swap(idx, largest);
            idx = largest;
        }
    }
}

pub fn heap_sort(data: &mut Vec<i32>) {
    // 전체를 힙으로 구성
    let n = data.len();
    // 마지막 내부 노드부터 루트 방향으로 sift_down
    for i in (0..n / 2).rev() {
        sift_down_sort(data, i, n);
    }

    // 루트를 맨 뒤로 배내고 힙 크기를 줄임
    for end in (1..n).rev() {
        data.swap(0, end);
        sift_down_sort(data, 0, end);
    }
}

fn sift_down_sort(data: &mut Vec<i32>, mut idx: usize, heap_size: usize) {
    loop {
        let left = 2 * idx + 1;
        let right = 2 * idx + 2;
        let mut largest = idx;

        if left < heap_size && data[left] > data[largest] {
            largest = left;
        }
        if right < heap_size && data[right] > data[largest] {
            largest = right;
        }

        if largest == idx {
            break;
        }

        data.swap(idx, largest);
        idx = largest;
    }
}
