use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

/// 양방향 연결 리스트의 노드
/// [Self::next]는 강한 참조([Rc]), [Self::prev]는 약한 참조([Weak]).
#[derive(Debug)]
struct Node<T> {
    data: T,
    /// 강한 참조
    next: Option<Rc<RefCell<Node<T>>>>,
    /// 약한 참조
    prev: Option<Weak<RefCell<Node<T>>>>,
}

impl<T> Node<T> {
    fn new(data: T) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            data,
            next: None,
            prev: None,
        }))
    }
}

/// 양방향 연결 리스트
pub struct DoublyLinkedList<T> {
    head: Option<Rc<RefCell<Node<T>>>>,
    tail: Option<Rc<RefCell<Node<T>>>>,
    len: usize,
}

impl<T> DoublyLinkedList<T> {
    pub fn new() -> Self {
        Self {
            head: None,
            tail: None,
            len: 0,
        }
    }

    /// 리스트 뒤에 노드를 추가한다.
    pub fn push_back(&mut self, data: T) {
        let new_node = Node::new(data);

        match self.tail.take() {
            None => {
                // 리스트가 비어 있으면 head와 tail 모두 새 노드
                self.head = Some(Rc::clone(&new_node));
                self.tail = Some(new_node);
            }
            Some(old_tail) => {
                // 새 노드의 prev를 기존 tail로 설정
                new_node.borrow_mut().prev = Some(Rc::downgrade(&old_tail));
                // 기존 tail의 next를 새 노드로 설정
                old_tail.borrow_mut().next = Some(Rc::clone(&new_node));
                self.tail = Some(new_node);
            }
        }
        self.len += 1;
    }

    /// 리스트 앞에 노드를 추가한다.
    pub fn push_front(&mut self, data: T) {
        let new_node = Node::new(data);

        match self.head.take() {
            None => {
                self.head = Some(Rc::clone(&new_node));
                self.tail = Some(new_node);
            }
            Some(old_head) => {
                // 기존 head의 prev를 새 노드로 (Weak)
                old_head.borrow_mut().prev = Some(Rc::downgrade(&new_node));
                // 새 노드의 next를 기존 head로 (Rc)
                new_node.borrow_mut().next = Some(old_head);
                self.head = Some(new_node);
            }
        }

        self.len += 1;
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 뒤에서 꺼낸다
    pub fn pop_back(&mut self) -> Option<T> {
        self.tail.take().map(|old_tail| {
            // Rc의 강한 카운트가 1이어야 소유권을 온전히 꺼낼 수 있다.
            // old_tail의 prev를 새 tail로 설정
            match old_tail.borrow_mut().prev.take() {
                None => {
                    // 마지막 노드였음
                    self.head.take();
                }
                Some(prev_weak) => {
                    // Weak -> Rc 업그레이드
                    if let Some(prev_rc) = prev_weak.upgrade() {
                        prev_rc.borrow_mut().next = None;
                        self.tail = Some(prev_rc);
                    }
                }
            }
            self.len -= 1;

            // Rc의 카운트가 1이면 try_unwrap으로 소유권 이동
            Rc::try_unwrap(old_tail)
                .ok()
                .expect("Rc 카운트가 1이어야 합니다")
                .into_inner()
                .data
        })
    }

    /// 앞에서 꺼낸다
    pub fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|old_head| {
            match old_head.borrow_mut().next.take() {
                None => {
                    self.tail.take();
                }
                Some(next_rc) => {
                    next_rc.borrow_mut().prev = None;
                    self.head = Some(next_rc);
                }
            }

            self.len -= 1;
            Rc::try_unwrap(old_head)
                .ok()
                .expect("Rc 카운트가 1이여야 합니다")
                .into_inner()
                .data
        })
    }
}

impl<T: Clone> DoublyLinkedList<T> {
    /// 앞 요소를 복제해 반환한다.
    /// [RefCell] 대여 수명을 외부에 노출하기 어려우므로 [Clone]을 활용
    pub fn peak_front(&self) -> Option<T> {
        self.head.as_ref().map(|node| node.borrow().data.clone())
    }

    pub fn peak_back(&self) -> Option<T> {
        self.tail.as_ref().map(|node| node.borrow().data.clone())
    }

    /// 앞에서 뒤로 순회하며 [Vec]으로 수집한다.
    pub fn to_vec_forward(&self) -> Vec<T> {
        let mut result = Vec::with_capacity(self.len);
        let mut curr = self.head.clone();
        while let Some(node) = curr {
            result.push(node.borrow().data.clone());
            curr = node.borrow().next.clone();
        }

        result
    }

    /// 뒤에서 앞으로 순회
    pub fn to_vec_backward(&self) -> Vec<T> {
        let mut result = Vec::with_capacity(self.len);
        let mut curr = self.tail.clone();
        while let Some(node) = curr {
            result.push(node.borrow().data.clone());
            curr = node.borrow().prev.as_ref().and_then(Weak::upgrade)
        }

        result
    }
}

impl<T> Default for DoublyLinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}
