use std::io::{self, Write};

/// Считывает строку; None означает конец ввода.
pub fn read_line(prompt: &str) -> Result<Option<String>, String> {
    print!("{}", prompt);
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut line = String::new();
    if io::stdin().read_line(&mut line).map_err(|e| e.to_string())? == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim().to_string()))
}

/// Считывает указанное количество целых чисел из одной строки.
pub fn numbers(prompt: &str, count: usize) -> Result<Vec<usize>, String> {
    let line = read_line(prompt)?.ok_or("Конец ввода")?;
    let values: Vec<usize> = line
        .split_whitespace()
        .map(|s| s.parse::<usize>())
        .collect::<Result<_, _>>()
        .map_err(|_| "Некорректные данные".to_string())?;
    if values.len() != count {
        return Err("Некорректное количество параметров".to_string());
    }
    Ok(values)
}
