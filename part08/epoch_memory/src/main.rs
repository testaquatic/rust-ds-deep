use std::sync::atomic::{self};

use crossbeam_epoch::{Atomic, Owned};

struct Node<T> {
    value: T,
    next: Atomic<Node<T>>,
}

struct EpochStack<T> {
    head: Atomic<Node<T>>,
}

impl<T> EpochStack<T> {
    pub fn new() -> Self {
        Self {
            head: Atomic::null(),
        }
    }

    pub fn push(&self, value: T) {
        let node = Owned::new(Node {
            value,
            next: Atomic::null(),
        });

        // 현재 스레드가 epoch에 참여
        let guard = crossbeam_epoch::pin();

        loop {
            let old_head = self.head.load(atomic::Ordering::Relaxed, &guard);
            node.next.store(old_head, atomic::Ordering::Relaxed);

            match self.head.compare_exchange(
                old_head,
                node,
                atomic::Ordering::Release,
                atomic::Ordering::Relaxed,
                &guard,
            ) {
                Ok(_) => break,
                Err(e) => {
                    // e.new은 실패한 Owned를 반환
                    // 재시도에서 재사용 (실제로는 루프 변수로)
                    let _ = e.new;
                    // 예시 단순화
                    break;
                }
            }
        }
    }

    pub fn pop(&self) -> Option<T> {
        let guard = crossbeam_epoch::pin();

        loop {
            let old_head = self.head.load(atomic::Ordering::Acquire, &guard);

            let node = unsafe { old_head.as_ref() }?;
            let next = node.next.load(atomic::Ordering::Relaxed, &guard);

            if self
                .head
                .compare_exchange(
                    old_head,
                    next,
                    atomic::Ordering::AcqRel,
                    atomic::Ordering::Relaxed,
                    &guard,
                )
                .is_ok()
            {
                // 즉시 해제하지 않고 defer_destroy로 예약
                // guard가 드롭되고 모든 스레드가 새 epoch로 이동하면 실제 해제
                unsafe {
                    let value = std::ptr::read(&(*(old_head.as_raw())).value);
                    guard.defer_destroy(old_head);
                    return Some(value);
                }
            }
        }
    }
}

fn main() {
    let stack = EpochStack::new();

    stack.push(10);
    stack.push(20);
    stack.push(30);

    println!("{:?}", stack.pop());
    println!("{:?}", stack.pop());
}
