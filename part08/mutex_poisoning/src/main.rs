use std::{
    sync::{Arc, Mutex},
    thread,
};

fn main() {
    let data = Arc::new(Mutex::new(0_i32));
    let data_clone = Arc::clone(&data);

    let _ = thread::spawn(move || {
        let _guard = data_clone.lock().unwrap();
        panic!("락을 들고 패닉!");
        // _guard가 드롭되지 않은 채 스레드 종료 -> poisoned
    })
    .join();

    // 오염된 뮤텍스 접근 시도
    match data.lock() {
        Ok(v) => println!("값: {}", v),
        Err(poisoned) => {
            println!("뮤텍스 오염! 마지막 값: {}", poisoned.into_inner());
            // into_inner()로 내부 데이터를 복구할 수 있음
        }
    }
}
