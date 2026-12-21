use std::time::{SystemTime, UNIX_EPOCH};

/// Учебный генератор псевдослучайных чисел xorshift64.
pub struct Random {
    state: u64,
}

impl Random {
    /// Создаёт независимый генератор с заданным начальным значением.
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 1 } else { seed },
        }
    }

    fn next(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }

    /// Возвращает число из включительного диапазона.
    pub fn range(&mut self, min: usize, max: usize) -> usize {
        let span = (max - min + 1) as u64;
        let limit = u64::MAX - u64::MAX % span;
        loop {
            let value = self.next() - 1;
            if value < limit {
                return min + (value % span) as usize;
            }
        }
    }
}

/// Формирует начальное значение для демонстрации гонки потоков.
pub fn time_seed(id: usize) -> u64 {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    time ^ (id as u64).wrapping_mul(0x9E3779B97F4A7C15)
}
