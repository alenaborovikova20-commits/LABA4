use std::hint::spin_loop;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Barrier, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub enum Primitive {
    Mutex,
    Semaphore,
    Barrier,
    SpinLock,
    SpinWait,
    Monitor,
}

pub const PRIMITIVES: [Primitive; 6] = [
    Primitive::Mutex,
    Primitive::Semaphore,
    Primitive::Barrier,
    Primitive::SpinLock,
    Primitive::SpinWait,
    Primitive::Monitor,
];

impl Primitive {
    /// Возвращает название примитива синхронизации.
    pub fn name(self) -> &'static str {
        match self {
            Self::Mutex => "Mutex",
            Self::Semaphore => "Semaphore",
            Self::Barrier => "Barrier",
            Self::SpinLock => "SpinLock",
            Self::SpinWait => "SpinWait",
            Self::Monitor => "Monitor",
        }
    }
}

/// Результат одного измерения.
pub struct TestResult {
    pub expected: u64,
    pub counter: u64,
    pub elapsed: Duration,
}

impl TestResult {
    /// Выводит результат на русском языке.
    pub fn print(&self, primitive: Primitive) {
        println!("\n{}", primitive.name());
        println!("Ожидаемое значение: {}", self.expected);
        println!("Полученное значение: {}", self.counter);
        println!("Время выполнения: {} мкс", self.elapsed.as_micros());
    }
}

fn run_workers<F>(count: usize, worker: F) -> Result<(), String>
where
    F: Fn(usize) -> Result<(), String> + Sync,
{
    thread::scope(|scope| -> Result<(), String> {
        let mut threads = Vec::new();
        for id in 0..count {
            let worker = &worker;
            threads.push(scope.spawn(move || worker(id)));
        }
        for handle in threads {
            handle.join().map_err(|_| "Ошибка рабочего потока")??;
        }
        Ok(())
    })
}

fn test_mutex(count: usize, iterations: usize) -> Result<(u64, Duration), String> {
    let counter = Mutex::new(0u64);
    let start = Instant::now();

    run_workers(count, |_| {
        for _ in 0..iterations {
            let mut value = counter.lock().map_err(|_| "Ошибка мьютекса")?;
            *value += 1;
        }
        Ok(())
    })?;

    let elapsed = start.elapsed();
    let value = counter.into_inner().map_err(|_| "Ошибка мьютекса")?;
    Ok((value, elapsed))
}

struct Semaphore {
    available: Mutex<bool>,
    cv: Condvar,
}

struct Permit<'a> {
    semaphore: &'a Semaphore,
}

impl Semaphore {
    fn new() -> Self {
        Self {
            available: Mutex::new(true),
            cv: Condvar::new(),
        }
    }

    fn acquire(&self) -> Result<Permit<'_>, String> {
        let available = self.available.lock().map_err(|_| "Ошибка семафора")?;
        let mut available = self
            .cv
            .wait_while(available, |free| !*free)
            .map_err(|_| "Ошибка семафора")?;
        *available = false;
        Ok(Permit { semaphore: self })
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        let mut available = self
            .semaphore
            .available
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        *available = true;
        drop(available);
        self.semaphore.cv.notify_one();
    }
}

// Атомарные load/store позволяют обойтись без unsafe.
// Неделимое увеличение обеспечивается примитивом, а не fetch_add.
fn increment(counter: &AtomicU64) {
    let value = counter.load(Ordering::Relaxed);
    counter.store(value + 1, Ordering::Relaxed);
}

fn test_semaphore(count: usize, iterations: usize) -> Result<(u64, Duration), String> {
    let semaphore = Semaphore::new();
    let counter = AtomicU64::new(0);
    let start = Instant::now();

    run_workers(count, |_| {
        for _ in 0..iterations {
            let _permit = semaphore.acquire()?;
            increment(&counter);
        }
        Ok(())
    })?;

    Ok((counter.load(Ordering::Relaxed), start.elapsed()))
}

fn test_barrier(count: usize, iterations: usize) -> Result<(u64, Duration), String> {
    let barrier = Barrier::new(count);
    let mut counters = vec![0u64; count];
    let start = Instant::now();

    thread::scope(|scope| -> Result<(), String> {
        let mut threads = Vec::new();
        for counter in &mut counters {
            let barrier = &barrier;
            threads.push(scope.spawn(move || {
                for _ in 0..iterations {
                    *counter += 1;
                    barrier.wait();
                }
            }));
        }
        for handle in threads {
            handle.join().map_err(|_| "Ошибка рабочего потока")?;
        }
        Ok(())
    })?;

    let elapsed = start.elapsed();
    Ok((counters.iter().sum(), elapsed))
}

fn test_spin_lock(count: usize, iterations: usize) -> Result<(u64, Duration), String> {
    let flag = AtomicBool::new(false);
    let counter = AtomicU64::new(0);
    let start = Instant::now();

    run_workers(count, |_| {
        for _ in 0..iterations {
            while flag.swap(true, Ordering::Acquire) {
                spin_loop();
            }
            increment(&counter);
            flag.store(false, Ordering::Release);
        }
        Ok(())
    })?;

    Ok((counter.load(Ordering::Relaxed), start.elapsed()))
}

fn test_spin_wait(count: usize, iterations: usize) -> Result<(u64, Duration), String> {
    let busy = AtomicBool::new(false);
    let counter = AtomicU64::new(0);
    let start = Instant::now();

    run_workers(count, |_| {
        for _ in 0..iterations {
            loop {
                while busy.load(Ordering::Relaxed) {
                    thread::yield_now();
                }

                if busy
                    .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
                    .is_ok()
                {
                    break;
                }
            }

            increment(&counter);
            busy.store(false, Ordering::Release);
        }
        Ok(())
    })?;

    Ok((counter.load(Ordering::Relaxed), start.elapsed()))
}

struct Monitor {
    busy: Mutex<bool>,
    cv: Condvar,
    counter: AtomicU64,
}

impl Monitor {
    fn new() -> Self {
        Self {
            busy: Mutex::new(false),
            cv: Condvar::new(),
            counter: AtomicU64::new(0),
        }
    }

    fn increment(&self) -> Result<(), String> {
        let busy = self.busy.lock().map_err(|_| "Ошибка монитора")?;
        let mut busy = self.cv.wait_while(busy, |busy| *busy).map_err(|_| "Ошибка монитора")?;
        *busy = true;
        drop(busy);

        increment(&self.counter);

        let mut busy = self.busy.lock().map_err(|_| "Ошибка монитора")?;
        *busy = false;
        drop(busy);
        self.cv.notify_one();
        Ok(())
    }

    fn get_counter(&self) -> u64 {
        self.counter.load(Ordering::Relaxed)
    }
}

fn test_monitor(count: usize, iterations: usize) -> Result<(u64, Duration), String> {
    let monitor = Monitor::new();
    let start = Instant::now();

    run_workers(count, |_| {
        for _ in 0..iterations {
            monitor.increment()?;
        }
        Ok(())
    })?;

    Ok((monitor.get_counter(), start.elapsed()))
}

/// Выполняет один тест синхронизации и возвращает точное время.
pub fn test(primitive: Primitive, count: usize, iterations: usize) -> Result<TestResult, String> {
    if !(1..=128).contains(&count) || !(1..=1_000_000).contains(&iterations) {
        return Err("Некорректные параметры теста".to_string());
    }

    let (counter, elapsed) = match primitive {
        Primitive::Mutex => test_mutex(count, iterations)?,
        Primitive::Semaphore => test_semaphore(count, iterations)?,
        Primitive::Barrier => test_barrier(count, iterations)?,
        Primitive::SpinLock => test_spin_lock(count, iterations)?,
        Primitive::SpinWait => test_spin_wait(count, iterations)?,
        Primitive::Monitor => test_monitor(count, iterations)?,
    };

    Ok(TestResult {
        expected: count as u64 * iterations as u64,
        counter,
        elapsed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_primitives() -> Result<(), String> {
        for primitive in PRIMITIVES {
            for count in [1, 3, 8] {
                let result = test(primitive, count, 1000)?;
                assert_eq!(result.counter, result.expected, "{}", primitive.name());
            }
        }
        Ok(())
    }

    #[test]
    fn invalid_count() {
        assert!(test(Primitive::Barrier, 0, 100).is_err());
    }
}
