use std::thread::{self, JoinHandle};

use crossbeam_channel::Receiver;

fn worker(id: usize, rx: Receiver<String>) {
    rx.into_iter()
        .for_each(|msg| println!("워커 {}: {}", id, msg));
    println!("워커 {} 종료 (채널 닫힘)", id);
}

fn main() {
    // unbounded: 메모리가 허용하는 한 무제한 버퍼
    let (tx, rx) = crossbeam_channel::unbounded();

    let mut handles = Vec::new();

    // 수신자를 3개의 워커에 복제해서 나눠줌(mpmc!)
    for id in 0..3 {
        let rx_clone = rx.clone();
        let th = thread::spawn(move || worker(id, rx_clone));
        handles.push(th);
    }

    (0..9)
        .try_for_each(|i| tx.send(format!("작업 {}", i)))
        .unwrap();

    // 모든 송신자 드롭 -> 채널 닫힘 -> 워커들 루프 종료
    drop(tx);

    handles.into_iter().try_for_each(JoinHandle::join).unwrap();
}
