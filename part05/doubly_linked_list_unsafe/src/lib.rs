use std::{marker::PhantomData, ptr::NonNull};

/// raw_pointer 기반 양방향 연결 리스트
struct Node<T> {
    data: T,
    next: Option<NonNull<Node<T>>>,
    prev: Option<NonNull<Node<T>>>,
}

/// 양방향 연결 리스트
/// [PhantomData<T>]로 T에 대한 소유권을 컴파일러에 선언
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}

impl<T> Node<T> {
    /// 힙에 노드를 할당하고 [NonNull]로 래핑해서 반환
    /// [Box::into_raw()]로 [Box]의 소유권을 포기하고 raw pointer를 얻는다.
    fn into_raw(data: T) -> NonNull<Node<T>> {
        let boxed = Box::new(Node {
            data,
            next: None,
            prev: None,
        });

        Box::into_non_null(boxed)
    }

    /// raw pointer를 다시 [Box]로 되살려 드롭한다.
    /// SAFETY: ptr이 Box::into_raw()로 만든 유효한 포인터여야 한다.
    #[allow(dead_code)]
    unsafe fn drop_in_place(ptr: NonNull<Node<T>>) {
        unsafe {
            std::mem::drop(Box::from_non_null(ptr));
        }
    }
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 리스트 뒤에 추가한다.
    pub fn push_back(&mut self, data: T) {
        let mut new_node = Node::into_raw(data);

        match self.tail {
            None => {
                // 빈 리스트
                self.head = Some(new_node);
                self.tail = Some(new_node);
            }
            Some(mut old_tail) => {
                // SAFETY: old_tail은 이 리스트가 소유한 유효한 포인터
                unsafe {
                    old_tail.as_mut().next = Some(new_node);
                    new_node.as_mut().prev = Some(old_tail);
                }
                self.tail = Some(new_node);
            }
        }

        self.len += 1;
    }

    /// 리스트 앞에 추가한다.
    pub fn push_front(&mut self, data: T) {
        let mut new_node = Node::into_raw(data);

        match self.head {
            None => {
                self.head = Some(new_node);
                self.tail = Some(new_node);
            }
            Some(mut old_head) => {
                // SAFETY: old_head는 이 리스트가 소유한 유효한 포인터
                unsafe {
                    old_head.as_mut().prev = Some(new_node);
                    new_node.as_mut().next = Some(old_head);
                }
                self.head = Some(new_node);
            }
        }

        self.len += 1;
    }

    /// 뒤에서 꺼낸다
    pub fn pop_back(&mut self) -> Option<T> {
        self.tail.map(|old_tail_ptr| {
            // SAFETY: old_tail은 이 리스트가 소유한 유효한 포인터
            unsafe {
                self.tail = old_tail_ptr.as_ref().prev;
                match self.tail {
                    None => self.head = None,
                    Some(mut new_tail) => new_tail.as_mut().next = None,
                }
                self.len -= 1;

                Box::from_non_null(old_tail_ptr).data
            }
        })
    }

    /// 앞에서 꺼낸다
    pub fn pop_front(&mut self) -> Option<T> {
        self.head.map(|old_head_ptr| {
            // SAFETY: old_head_ptr은 이 리스트가 소유한 유효한 포인터
            unsafe {
                self.head = old_head_ptr.as_ref().next;
                match self.head {
                    None => self.tail = None,
                    Some(mut new_head) => new_head.as_mut().prev = None,
                }
                self.len -= 1;

                Box::from_non_null(old_head_ptr).data
            }
        })
    }

    /// 앞 요소 참조
    pub fn peak_front(&self) -> Option<&T> {
        // SAFETY: head가 Some이면 유효한 포인터
        self.head.map(|ptr| unsafe { &ptr.as_ref().data })
    }

    /// 뒤 요소 참조
    pub fn peak_back(&self) -> Option<&T> {
        // SAFETY: tail이 Some이면 유효한 포인터
        self.tail.map(|ptr| unsafe { &ptr.as_ref().data })
    }

    /// 앞 요소 가변 참조
    pub fn peak_front_mut(&mut self) -> Option<&mut T> {
        // SAFETY: head가 Some이면 유효한 포인터
        // &mut self가 독점적 접근 보장
        self.head.map(|mut ptr| unsafe { &mut ptr.as_mut().data })
    }
}

/// 불변 이터레이터
pub struct Iter<'a, T> {
    front: Option<NonNull<Node<T>>>,
    back: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            front: self.head,
            back: self.tail,
            len: self.len,
            _marker: PhantomData,
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.len == 0 {
            return None;
        }

        self.front.map(|ptr| {
            // SAFETY: ptr은 유효한 노드, len > 0 이면 front는 유효
            unsafe {
                let node = ptr.as_ref();
                self.front = node.next;
                self.len -= 1;

                &node.data
            }
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<'a, T> DoubleEndedIterator for Iter<'a, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.len == 0 {
            return None;
        }

        self.back.map(|ptr| {
            // SAFETY: ptr은 유효한 노드, len > 0 이면 back은 유효
            unsafe {
                let node = ptr.as_ref();
                self.back = node.prev;
                self.len -= 1;

                &node.data
            }
        })
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // 앞 자리부터 순차적으로 해제
        while let Some(item) = self.pop_front() {
            std::mem::drop(item);
        }
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::LinkedList;

    #[test]
    fn push_pop() {
        let mut list = LinkedList::new();
        list.push_back(1);
        list.push_back(2);
        list.push_back(3);

        assert_eq!(list.pop_front(), Some(1));
        assert_eq!(list.pop_back(), Some(3));
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn iter_forward_backward() {
        let mut list = LinkedList::new();
        for i in 1..=5 {
            list.push_back(i);
        }
        let fwd = list.iter().collect::<Vec<_>>();
        let bwd = list.iter().rev().collect::<Vec<_>>();
        assert_eq!(fwd, vec![&1, &2, &3, &4, &5]);
        assert_eq!(bwd, vec![&5, &4, &3, &2, &1]);
    }

    #[test]
    fn drop_does_not_leak() {
        // 메모리 누수는 이 테스트만으로 탐지 불가
        // Miri 아래에서 실행 시 leak 감지됨
        let mut list = LinkedList::new();
        for i in 0..1000 {
            list.push_back(format!("item-{}", i));
        }
        // list는 여기에서 드롭됨
    }
}
