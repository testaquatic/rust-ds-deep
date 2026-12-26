use std::{
    sync::{Arc, Condvar, Mutex},
    thread::{self, JoinHandle},
};

type Job = Box<dyn FnOnce() + Send + 'static>;

struct WorkQueue {
    queue: Mutex<Vec<Job>>,
    condvar: Condvar,
}

impl WorkQueue {
    fn new() -> Arc<Self> {
        Arc::new(WorkQueue {
            queue: Mutex::new(Vec::new()),
            condvar: Condvar::new(),
        })
    }

    fn push(&self, job: Job) {
        self.queue.lock().unwrap().push(job);
        // 대기 중인 워커 스레드 하나 깨우기
        self.condvar.notify_one();
    }

    fn pop_blocking(&self) -> Job {
        let mut q = self.queue.lock().unwrap();
        loop {
            if let Some(job) = q.pop() {
                return job;
            }
            // 락 해제 후 대기
            q = self.condvar.wait(q).unwrap();
        }
    }
}

fn main() {
    let wq = WorkQueue::new();
    let mut handles = Vec::new();

    // 워커 스레드 4개
    for _id in 0..4 {
        let wq_clone = Arc::clone(&wq);
        handles.push(thread::spawn(move || {
            loop {
                let job = wq_clone.pop_blocking();
                job();
                // 실제 스레드 풀에서는 종료 신호를 받으면 break
                // 예시 단순화
                break;
            }
        }));
    }

    // 작업 추가
    for i in 0..4 {
        let wq_clone = Arc::clone(&wq);
        wq_clone.push(Box::new(move || println!("작업 {} 실행", i)));
    }

    handles.into_iter().try_for_each(JoinHandle::join).unwrap();
}
