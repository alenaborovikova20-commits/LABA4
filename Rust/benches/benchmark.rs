use lab4::synchronization::{test, PRIMITIVES};

fn main() -> Result<(), String> {
    let count = 3;
    let iterations = 10_000;
    let repetitions = 5;

    println!("Сравнение примитивов синхронизации");
    println!("Потоков: {}, итераций: {}, повторений: {}", count, iterations, repetitions);

    for primitive in PRIMITIVES {
        // Предварительный запуск не включаем в статистику.
        let warmup = test(primitive, count, iterations)?;
        if warmup.counter != warmup.expected {
            return Err(format!("{}: ошибка результата", primitive.name()));
        }

        let mut samples = Vec::new();
        for _ in 0..repetitions {
            let result = test(primitive, count, iterations)?;
            if result.counter != result.expected {
                return Err(format!("{}: ошибка результата", primitive.name()));
            }
            samples.push(result.elapsed.as_secs_f64() * 1_000_000.0);
        }

        samples.sort_by(f64::total_cmp);
        let mean = samples.iter().sum::<f64>() / repetitions as f64;

        println!("\n{}", primitive.name());
        println!("Среднее время: {:.3} мкс", mean);
        println!("Медиана: {:.3} мкс", samples[repetitions / 2]);
        println!("Минимальное время: {:.3} мкс", samples[0]);
        println!("Максимальное время: {:.3} мкс", samples[repetitions - 1]);
    }

    Ok(())
}
