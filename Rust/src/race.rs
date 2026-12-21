use crate::random::{time_seed, Random};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

fn race_worker(id: usize, symbols: usize, output: &Mutex<()>) -> Result<(), String> {
    let mut generator = Random::new(time_seed(id));
    for _ in 0..symbols {
        let symbol = generator.range(33, 126) as u8 as char;
        {
            let _guard = output.lock().map_err(|_| "Ошибка блокировки вывода")?;
            println!("Поток {}: {}", id, symbol);
        }
        thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

/// Запускает независимые потоки и измеряет время их выполнения.
pub fn run_race(count: usize, symbols: usize) -> Result<(), String> {
    let output = Mutex::new(());
    let start = Instant::now();

    thread::scope(|scope| -> Result<(), String> {
        let mut threads = Vec::new();
        for id in 1..=count {
            let output = &output;
            threads.push(scope.spawn(move || race_worker(id, symbols, output)));
        }
        for worker in threads {
            worker.join().map_err(|_| "Ошибка рабочего потока")??;
        }
        Ok(())
    })?;

    println!("\nВремя выполнения: {} мкс", start.elapsed().as_micros());
    Ok(())
}
