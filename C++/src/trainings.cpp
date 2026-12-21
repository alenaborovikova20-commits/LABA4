#include "trainings.h"
#include <iostream>
#include <string>
#include <thread>
#include <chrono>
#include <random>
#include <iomanip>

using namespace std;

struct Training {
	int day, month, year;
	int hour, minute;
	string trainer;};

int WeekDay(const Training& t) {
	int offsets[] = {0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4};
	int year = t.year;
	if (t.month < 3) year--;
	int day = (year + year / 4 - year / 100 + year / 400 + offsets[t.month - 1] + t.day) % 7;
	return day == 0 ? 7 : day;
}

void Search(const Training* data, bool* found, int begin, int end, int day) {
	for (int i = begin; i < end; i++)
		found[i] = WeekDay(data[i]) == day;
}

void RunTrainings() {
	int size, count, day;
	cout << "Количество тренировок, потоков и день недели (1-7): ";
	if (!(cin >> size >> count >> day) || size < 1 || size > 1000000 || count < 1 || count > 128 || day < 1 || day > 7) {
		cout << "Некорректные данные\n";
		return;
	}
	if (count > size) count = size;
	Training* data = new Training[size];
	bool* single = new bool[size];
	bool* parallel = new bool[size];
	thread* threads = new thread[count];
	int mode;
	cout << "1 — случайные данные, 2 — ручной ввод: ";
	if (!(cin >> mode) || (mode != 1 && mode != 2)) {
		delete[] data; delete[] single; delete[] parallel; delete[] threads;
		return;
	}
	mt19937 gen(42);
	string names[] = {"Иванов Иван Иванович", "Петров Петр Петрович", "Сидорова Анна Олеговна"};
	int days[] = {31,28,31,30,31,30,31,31,30,31,30,31};
	bool valid = true;
	for (int i = 0; i < size; i++) {
		Training& t = data[i];
		if (mode == 1) {
			t.year = 2026;
			t.month = uniform_int_distribution<int>(1,12)(gen);
			t.day = uniform_int_distribution<int>(1,days[t.month-1])(gen);
			t.hour = uniform_int_distribution<int>(8,21)(gen);
			t.minute = 0;
			t.trainer = names[uniform_int_distribution<int>(0,2)(gen)];
		} else {
			cout << "День месяц год час минута ФИО: ";
			if (!(cin >> t.day >> t.month >> t.year >> t.hour >> t.minute) || !getline(cin >> ws,t.trainer) || t.year < 1 || t.year > 9999 || t.month < 1 || t.month > 12 || t.hour < 0 || t.hour > 23 || t.minute < 0 || t.minute > 59) { valid = false; break; }
			int limit = days[t.month-1];
			if (t.month == 2 && t.year % 4 == 0 && (t.year % 100 != 0 || t.year % 400 == 0)) limit++;
			if (t.day < 1 || t.day > limit) { valid = false; break; }
		}
	}
	if (valid) {
		chrono::steady_clock::time_point start = chrono::steady_clock::now();
		Search(data, single, 0, size, day);
		chrono::steady_clock::time_point middle = chrono::steady_clock::now();
		for (int i = 0; i < count; i++)
			threads[i] = thread(Search, data, parallel, size * i / count, size * (i + 1) / count, day);
		for (int i = 0; i < count; i++) threads[i].join();
		chrono::steady_clock::time_point end = chrono::steady_clock::now();
		int total = 0;
		bool equal = true;
		for (int i = 0; i < size; i++) {
			if (single[i] != parallel[i]) equal = false;
			if (!parallel[i]) continue;
			total++;
			Training& t = data[i];
			cout << t.day << '.' << t.month << '.' << t.year << ' ' << setfill('0') << setw(2) << t.hour << ':' << setw(2) << t.minute << setfill(' ') << ' ' << t.trainer << '\n';
		}
		cout << "Найдено: " << total << "\nСовпадение результатов: " << (equal ? "да" : "нет") << '\n';
		cout << "Один поток: " << chrono::duration<double, micro>(middle-start).count() << " мкс\n";
		cout << "Несколько потоков: " << chrono::duration<double, micro>(end-middle).count() << " мкс\n";
	} else cout << "Некорректная тренировка\n";
	delete[] data;
	delete[] single;
	delete[] parallel;
	delete[] threads;
}
