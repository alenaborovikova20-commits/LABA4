use crate::{input, random::Random};
use std::thread;
use std::time::Instant;

const DAYS: [usize; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// Запись о тренировке.
pub struct Training {
    pub day: usize,
    pub month: usize,
    pub year: usize,
    pub hour: usize,
    pub minute: usize,
    pub trainer: String,
}

fn days_in_month(month: usize, year: usize) -> usize {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    DAYS[month - 1] + if month == 2 && leap { 1 } else { 0 }
}

fn valid(training: &Training) -> bool {
    (1..=9999).contains(&training.year)
        && (1..=12).contains(&training.month)
        && (1..=days_in_month(training.month, training.year)).contains(&training.day)
        && training.hour < 24
        && training.minute < 60
        && !training.trainer.trim().is_empty()
}

/// Вычисляет день недели корректной даты: понедельник — 1, воскресенье — 7.
pub fn week_day(training: &Training) -> usize {
    let offsets = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut year = training.year;

    if training.month < 3 {
        year -= 1;
    }

    let day = (year + year / 4 - year / 100 + year / 400
        + offsets[training.month - 1]
        + training.day)
        % 7;

    if day == 0 {
        7
    } else {
        day
    }
}

fn search(data: &[Training], found: &mut [bool], day: usize) {
    for (training, result) in data.iter().zip(found.iter_mut()) {
        *result = week_day(training) == day;
    }
}

fn search_parallel(
    data: &[Training],
    found: &mut [bool],
    count: usize,
    day: usize,
) -> Result<(), String> {
    thread::scope(|scope| -> Result<(), String> {
        let mut threads = Vec::new();
        let size = data.len();
        let mut remaining = found;

        for i in 0..count {
            let begin = size * i / count;
            let end = size * (i + 1) / count;

            // Разделяем изменяемый массив на непересекающиеся срезы.
            let (part, rest) = remaining.split_at_mut(end - begin);
            remaining = rest;
            let data_part = &data[begin..end];

            threads.push(scope.spawn(move || search(data_part, part, day)));
        }

        for handle in threads {
            handle.join().map_err(|_| "Ошибка рабочего потока")?;
        }

        Ok(())
    })
}

fn generate(size: usize) -> Vec<Training> {
    let mut generator = Random::new(42);
    let names = [
        "Иванов Иван Иванович",
        "Петров Петр Петрович",
        "Сидорова Анна Олеговна",
    ];
    let mut data = Vec::with_capacity(size);

    for _ in 0..size {
        let year = 2026;
        let month = generator.range(1, 12);
        data.push(Training {
            day: generator.range(1, DAYS[month - 1]),
            month,
            year,
            hour: generator.range(8, 21),
            minute: 0,
            trainer: names[generator.range(0, 2)].to_string(),
        });
    }

    data
}

fn read_training() -> Result<Training, String> {
    let line = input::read_line("День месяц год час минута ФИО: ")?.ok_or("Конец ввода")?;
    let mut parts = line.split_whitespace();
    fn number(parts: &mut std::str::SplitWhitespace<'_>) -> Result<usize, String> {
        parts
            .next()
            .ok_or("Недостаточно данных".to_string())?
            .parse()
            .map_err(|_| "Некорректная тренировка".to_string())
    }

    let day = number(&mut parts)?;
    let month = number(&mut parts)?;
    let year = number(&mut parts)?;
    let hour = number(&mut parts)?;
    let minute = number(&mut parts)?;
    let trainer = parts.collect::<Vec<_>>().join(" ");

    let training = Training {
        day,
        month,
        year,
        hour,
        minute,
        trainer,
    };

    if !valid(&training) {
        return Err("Некорректная тренировка".to_string());
    }

    Ok(training)
}

/// Выполняет однопоточный и многопоточный поиск тренировок.
pub fn run_trainings() -> Result<(), String> {
    let values = input::numbers("Количество тренировок, потоков и день недели (1-7): ", 3)?;
    let size = values[0];
    let count = values[1];
    let day = values[2];

    if !(1..=1_000_000).contains(&size)
        || !(1..=128).contains(&count)
        || !(1..=7).contains(&day)
    {
        return Err("Некорректные данные".to_string());
    }

    let count = count.min(size);
    let mode = input::numbers("1 - случайные данные, 2 - ручной ввод: ", 1)?[0];
    let data = match mode {
        1 => generate(size),
        2 => {
            let mut data = Vec::with_capacity(size);
            for _ in 0..size {
                data.push(read_training()?);
            }
            data
        }
        _ => return Err("Некорректный режим ввода".to_string()),
    };

    let mut single = vec![false; size];
    let mut parallel = vec![false; size];

    let start = Instant::now();
    search(&data, &mut single, day);
    let single_time = start.elapsed();

    let start = Instant::now();
    search_parallel(&data, &mut parallel, count, day)?;
    let parallel_time = start.elapsed();

    let mut total = 0;
    for (training, found) in data.iter().zip(&parallel) {
        if *found {
            total += 1;
            println!(
                "{}.{}.{} {:02}:{:02} {}",
                training.day, training.month, training.year,
                training.hour, training.minute, training.trainer
            );
        }
    }

    println!("Найдено: {}", total);
    println!("Совпадение результатов: {}", if single == parallel { "да" } else { "нет" });
    println!("Один поток: {:.3} мкс", single_time.as_secs_f64() * 1_000_000.0);
    println!("Несколько потоков: {:.3} мкс", parallel_time.as_secs_f64() * 1_000_000.0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn training(day: usize, month: usize, year: usize) -> Training {
        Training { day, month, year, hour: 10, minute: 0, trainer: "Тренер".to_string() }
    }

    #[test]
    fn weekdays_and_leap_years() {
        assert_eq!(week_day(&training(7, 12, 2026)), 1);
        assert_eq!(week_day(&training(13, 12, 2026)), 7);
        assert_eq!(week_day(&training(29, 2, 2024)), 4);
        assert!(valid(&training(29, 2, 2000)));
        assert!(!valid(&training(29, 2, 1900)));
    }

    #[test]
    fn parallel_search_uneven() -> Result<(), String> {
        let data = generate(10003);
        for day in 1..=7 {
            let mut single = vec![false; data.len()];
            let mut parallel = vec![false; data.len()];
            search(&data, &mut single, day);
            search_parallel(&data, &mut parallel, 7, day)?;
            assert_eq!(single, parallel);
        }
        Ok(())
    }

    #[test]
    fn empty_result() -> Result<(), String> {
        let data = vec![training(7, 12, 2026)];
        let mut result = vec![true];
        search_parallel(&data, &mut result, 1, 7)?;
        assert_eq!(result, vec![false]);
        Ok(())
    }
}
