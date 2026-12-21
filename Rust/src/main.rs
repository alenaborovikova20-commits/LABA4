use lab4::{input, race, readers_writers, synchronization, trainings};

fn run_task1() -> Result<(), String> {
    println!("\nГонка потоков");

    let count = input::numbers("Введите количество потоков: ", 1)?[0];
    let symbols = input::numbers("Введите количество символов: ", 1)?[0];

    if !(1..=128).contains(&count) || symbols == 0 {
        return Err("Некорректные данные".to_string());
    }

    race::run_race(count, symbols)?;

    println!("\nСравнение примитивов синхронизации");
    let iterations = input::numbers("Введите количество итераций: ", 1)?[0];
    if !(1..=1_000_000).contains(&iterations) {
        return Err("Некорректные данные".to_string());
    }

    for primitive in synchronization::PRIMITIVES {
        let result = synchronization::test(primitive, count, iterations)?;
        result.print(primitive);
    }

    Ok(())
}

fn print_menu() {
    println!("\nЛабораторная работа № 4");
    println!("Многопоточность. Вариант 3");
    println!("1. Гонка потоков и примитивы синхронизации");
    println!("2. Многопоточный поиск тренировок");
    println!("3. Задача читателей и писателей");
    println!("0. Выход");
}

fn main() {
    loop {
        print_menu();
        let choice = match input::read_line("Выберите задание: ") {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(error) => {
                eprintln!("{}", error);
                break;
            }
        };

        let result = match choice.as_str() {
            "1" => run_task1(),
            "2" => trainings::run_trainings(),
            "3" => readers_writers::run_readers_writers(),
            "0" => {
                println!("Завершение работы.");
                break;
            }
            _ => Err("Некорректный пункт меню".to_string()),
        };

        if let Err(error) = result {
            eprintln!("{}", error);
        }
    }
}
