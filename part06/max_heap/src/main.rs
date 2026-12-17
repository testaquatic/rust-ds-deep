use std::collections::BinaryHeap;

use max_heap::{MaxHeap, heap_sort};

#[derive(PartialEq, Eq)]
struct Task {
    priority: i32,
    title: String,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority.cmp(&other.priority)
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    // 커스텀 힙 테스트
    let mut heap = MaxHeap::new();
    for v in [3, 1, 7, 5, 2, 8, 4] {
        heap.push(v);
    }

    print!("pop 순서: ");
    while let Some(v) = heap.pop() {
        print!("{} ", v);
    }
    println!();

    // 힙 정렬 테스트
    let mut data = vec![5, 3, 8, 1, 9, 2, 7, 4, 6];
    heap_sort(&mut data);
    println!("힙 정렬: {:?}", data);

    let mut scheduler = BinaryHeap::new();
    scheduler.push(Task {
        priority: 3,
        title: String::from("저장 백업"),
    });
    scheduler.push(Task {
        priority: 10,
        title: String::from("긴급 패치"),
    });
    scheduler.push(Task {
        priority: 7,
        title: String::from("로그 분석"),
    });

    while let Some(task) = scheduler.pop() {
        println!("처리: [{}] {}", task.priority, task.title);
    }
}
