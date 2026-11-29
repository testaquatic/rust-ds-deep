/// [Box] 기반 단방향 연결 리스트.
#[derive(Debug)]
pub enum List<T> {
    /// 빈 리스트 또는 끝
    Nil,
    /// 데이터와 다음 노드를 보유
    Cons(T, Box<List<T>>),
}

/// 편의 메서드와 길이 추적을 위한 래퍼
pub struct LinkedList<T> {
    head: List<T>,
    len: usize,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: List::Nil,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 리스트 앞에 요소를 추가한다
    /// 기존 head를 새 Cons 노드의 tail로 이동시킨다.
    pub fn push_front(&mut self, data: T) {
        // std::mem::replace로 head를 Nil로 잠시 교체한 후 꺼낸다.
        // 이렇게 하면 &mut self를 통한 부분 이동 문제를 회피한다.
        let old_head = std::mem::replace(&mut self.head, List::Nil);
        self.head = List::Cons(data, Box::new(old_head));
        self.len += 1;
    }

    /// 리스트 앞에서 요소를 꺼낸다
    pub fn pop_front(&mut self) -> Option<T> {
        let old_head = std::mem::replace(&mut self.head, List::Nil);
        match old_head {
            List::Nil => None,
            List::Cons(data, next) => {
                // Box를 역참조해 소유권을 이동
                self.head = *next;
                self.len -= 1;

                Some(data)
            }
        }
    }

    /// 앞 요소를 참조한다.(소유권 이동 없음)
    pub fn peak_front(&self) -> Option<&T> {
        match &self.head {
            List::Nil => None,
            List::Cons(data, _) => Some(data),
        }
    }

    /// 앞 요소를 가변 참조한다.
    pub fn peak_front_mut(&mut self) -> Option<&mut T> {
        match &mut self.head {
            List::Nil => None,
            List::Cons(data, _) => Some(data),
        }
    }
}

/// 불변 순회 이터레이터
pub struct Iter<'a, T> {
    next: &'a List<T>,
}

impl<T> LinkedList<T> {
    pub fn iter(&self) -> Iter<'_, T> {
        Iter { next: &self.head }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        match self.next {
            List::Nil => None,
            List::Cons(data, tail) => {
                // Box<List<T>>를 역참조해 &List<T> 획득
                self.next = tail;

                Some(data)
            }
        }
    }
}

/// 소유권을 소비하는 이터레이터
pub struct IntoIter<T>(LinkedList<T>);

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop_front()
    }
}

impl<T> IntoIterator for LinkedList<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter(self)
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // pop_front를 반복해 순차적으로 해제(재귀 없음)
        // 차이가 없는 코드이지만 명시적으로 표현했다.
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
