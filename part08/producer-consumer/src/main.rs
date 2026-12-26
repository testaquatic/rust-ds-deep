use std::{
    sync::{Arc, Mutex, mpsc},
    thread::{self, JoinHandle},
    time::Duration,
};

enum Task {
    Process(String),
    Shutdown,
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let rx = Arc::new(Mutex::new(rx));

    let mut workers = Vec::new();

    // 워커 3개 생성(하나의 rx를 공유 - mpsc의 한계를 Mutex로 해결)
    for id in 0..3 {
        let rx_clone = Arc::clone(&rx);
        let th = thread::spawn(move || {
            loop {
                let task = rx_clone.lock().unwrap().recv().unwrap();
                match task {
                    Task::Process(url) => {
                        // 처리 시뮬레이션
                        thread::sleep(Duration::from_millis(10));
                        println!("워커 {}: {} 처리 완료", id, url);
                    }
                    Task::Shutdown => {
                        println!("워커 {} 종료", id);
                        break;
                    }
                }
            }
        });
        workers.push(th);
    }

    // 작업 제출
    (0..9)
        .try_for_each(|i| tx.send(Task::Process(format!("https://example.com/page/{}", i))))
        .unwrap();

    // 종료 신호 (워커 수 만큼)
    (0..3).try_for_each(|_| tx.send(Task::Shutdown)).unwrap();

    // 워커들이 종료될 때까지 기다림
    workers.into_iter().try_for_each(JoinHandle::join).unwrap();
}
