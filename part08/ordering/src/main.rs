use std::{
    sync::{
        Arc,
        atomic::{self, AtomicBool, AtomicUsize},
    },
    thread,
};

fn main() {
    let data = Arc::new(AtomicUsize::new(0));
    let ready = Arc::new(AtomicBool::new(false));

    let data_w = Arc::clone(&data);
    let ready_w = Arc::clone(&ready);

    let writer = thread::spawn(move || {
        // 데이터 먼저 쓰기
        data_w.store(42, atomic::Ordering::Relaxed);
        // Release: data 쓰기가 완료됐음을 알림
        ready_w.store(true, atomic::Ordering::Release);
    });

    let data_r = Arc::clone(&data);
    let ready_r = Arc::clone(&ready);

    let reader = thread::spawn(move || {
        // Acquire: ready가 true가 될 때까지 기다리고,
        // true가 되면 Release 이전의 모든 쓰기가 보임
        while !ready_r.load(atomic::Ordering::Acquire) {
            std::hint::spin_loop();
        }
        // 여기에서 data가 42임을 보장
        println!("data: {}", data_r.load(atomic::Ordering::Relaxed));
    });

    writer.join().unwrap();
    reader.join().unwrap();
}
