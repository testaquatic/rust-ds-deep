use std::{
    ptr,
    sync::atomic::{self, AtomicPtr},
};

struct Node<T> {
    value: T,
    next: *mut Node<T>,
}

pub struct LockFreeStack<T> {
    head: AtomicPtr<Node<T>>,
}

impl<T> LockFreeStack<T> {
    pub fn new() -> Self {
        Self {
            head: AtomicPtr::new(ptr::null_mut()),
        }
    }

    pub fn push(&self, value: T) {
        let node = Box::into_raw(Box::new(Node {
            value,
            next: ptr::null_mut(),
        }));

        loop {
            // 현재 헤드를 읽어 새 노드의 next로 설정
            let old_head = self.head.load(atomic::Ordering::Relaxed);
            unsafe {
                (*node).next = old_head;
            }

            // CAS: 헤드가 여전히 old_head이면 node로 교체
            if self
                .head
                .compare_exchange(
                    old_head,
                    node,
                    // 성공: 노드 초기화가 완료됐음을 알림
                    atomic::Ordering::Release,
                    // 실패: 재시도 할 뿐이므로 약한 순서
                    atomic::Ordering::Relaxed,
                )
                .is_ok()
            {
                // 성공: 루프 탈출
                break;
            }
            // 실패: 다른 스레드가 먼저 변경, 재시도
        }
    }

    pub fn pop_unsafe(&self) -> Option<T> {
        loop {
            let old_head = self.head.load(atomic::Ordering::Acquire);
            if old_head.is_null() {
                return None;
            }

            let next = unsafe { (*old_head).next };

            if self
                .head
                .compare_exchange(
                    old_head,
                    next,
                    atomic::Ordering::AcqRel,
                    atomic::Ordering::Relaxed,
                )
                .is_ok()
            {
                // 문제: 다른 스레드가 아직 old_head를 참조 중일 수 있음

                let value = unsafe { Box::from_raw(old_head).value };
                // use-after-fee 가능!
                return Some(value);
            }
        }
    }
}

/// SAFETY: T: Send이면 스레드간 이동 안전
unsafe impl<T: Send> Send for LockFreeStack<T> {}
unsafe impl<T: Send> Sync for LockFreeStack<T> {}

impl<T> Default for LockFreeStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

fn main() {
    let stack = LockFreeStack::new();
    stack.push(1);
    stack.push(2);
    stack.push(3);

    println!("push 완료 (메모리 해제 생략 - 실제 구현 필요)");
}
