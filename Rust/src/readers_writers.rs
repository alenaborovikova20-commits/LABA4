use crate::input;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Default)]
struct State {
    readers: usize,
    waiting_readers: usize,
    waiting_writers: usize,
    writing: bool,
}

impl State {
    fn can_read(&self, writer_priority: bool) -> bool {
        !self.writing && (!writer_priority || self.waiting_writers == 0)
    }

    fn can_write(&self, writer_priority: bool) -> bool {
        !self.writing && self.readers == 0 && (writer_priority || self.waiting_readers == 0)
    }
}

struct Storage {
    state: Mutex<State>,
    output: Mutex<()>,
    cv: Condvar,
    writer_priority: bool,
    value: AtomicUsize,
    print: bool,
    delay: Duration,
}

impl Storage {
    fn new(writer_priority: bool, print: bool, delay: Duration) -> Self {
        Self {
            state: Mutex::new(State::default()),
            output: Mutex::new(()),
            cv: Condvar::new(),
            writer_priority,
            value: AtomicUsize::new(0),
            print,
            delay,
        }
    }

    fn read(&self, id: usize) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|_| "Ошибка блокировки")?;
        state.waiting_readers += 1;

        let mut state = self
            .cv
            .wait_while(state, |state| !state.can_read(self.writer_priority))
            .map_err(|_| "Ошибка ожидания читателя")?;

        state.waiting_readers -= 1;
        state.readers += 1;
        drop(state);

        let value = self.value.load(Ordering::Relaxed);
        if self.print {
            let _output = self.output.lock().map_err(|_| "Ошибка вывода")?;
            println!("Читатель {}: {}", id, value);
        }
        thread::sleep(self.delay);

        let mut state = self.state.lock().map_err(|_| "Ошибка блокировки")?;
        state.readers -= 1;
        drop(state);
        self.cv.notify_all();
        Ok(())
    }

    fn write(&self, id: usize) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|_| "Ошибка блокировки")?;
        state.waiting_writers += 1;

        let mut state = self
            .cv
            .wait_while(state, |state| !state.can_write(self.writer_priority))
            .map_err(|_| "Ошибка ожидания писателя")?;

        state.waiting_writers -= 1;
        state.writing = true;
        drop(state);

        // Доступ исключительный по условиям допуска.
        let value = self.value.load(Ordering::Relaxed) + 1;
        self.value.store(value, Ordering::Relaxed);
        if self.print {
            let _output = self.output.lock().map_err(|_| "Ошибка вывода")?;
            println!("Писатель {}: {}", id, value);
        }
        thread::sleep(self.delay);

        let mut state = self.state.lock().map_err(|_| "Ошибка блокировки")?;
        state.writing = false;
        drop(state);
        self.cv.notify_all();
        Ok(())
    }
}

fn execute(
    readers: usize,
    writers: usize,
    iterations: usize,
    priority: bool,
    print: bool,
    delay: Duration,
) -> Result<usize, String> {
    let storage = Storage::new(priority, print, delay);

    thread::scope(|scope| -> Result<(), String> {
        let mut threads = Vec::new();

        for i in 0..readers + writers {
            let storage = &storage;
            threads.push(scope.spawn(move || -> Result<(), String> {
                for _ in 0..iterations {
                    if i < readers {
                        storage.read(i + 1)?;
                    } else {
                        storage.write(i - readers + 1)?;
                    }
                }
                Ok(())
            }));
        }

        for handle in threads {
            handle.join().map_err(|_| "Ошибка рабочего потока")??;
        }
        Ok(())
    })?;

    Ok(storage.value.load(Ordering::Relaxed))
}

/// Запускает задачу с выбранным приоритетом читателей или писателей.
pub fn run_readers_writers() -> Result<(), String> {
    let values = input::numbers(
        "Читатели, писатели, число операций, приоритет (1 - читатели, 2 - писатели): ",
        4,
    )?;

    let (readers, writers, iterations, priority) = (values[0], values[1], values[2], values[3]);

    if !(1..=64).contains(&readers)
        || !(1..=64).contains(&writers)
        || !(1..=1000).contains(&iterations)
        || !(1..=2).contains(&priority)
    {
        return Err("Некорректные данные".to_string());
    }

    let value = execute(
        readers,
        writers,
        iterations,
        priority == 2,
        true,
        Duration::from_millis(10),
    )?;
    println!("Итог: {}, ожидалось: {}", value, writers * iterations);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_conditions() {
        let state = State { waiting_readers: 2, waiting_writers: 2, ..State::default() };
        assert!(state.can_read(false));
        assert!(!state.can_write(false));
        assert!(!state.can_read(true));
        assert!(state.can_write(true));

        let state = State { readers: 1, ..State::default() };
        assert!(!state.can_write(true));
        assert!(state.can_read(false));

        let state = State { writing: true, ..State::default() };
        assert!(!state.can_read(false));
        assert!(!state.can_write(true));
    }

    #[test]
    fn both_priorities() -> Result<(), String> {
        for priority in [false, true] {
            let result = execute(4, 3, 100, priority, false, Duration::ZERO)?;
            assert_eq!(result, 300);
        }
        Ok(())
    }
}
