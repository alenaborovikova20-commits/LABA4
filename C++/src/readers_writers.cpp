#include "readers_writers.h"
#include <iostream>
#include <thread>
#include <mutex>
#include <condition_variable>
#include <chrono>

using namespace std;

class Storage {
	public:
	mutex mtx, output;
	condition_variable cv;
	int readers = 0, waiting_readers = 0, waiting_writers = 0;
	bool writing = false, writer_priority;
	int value = 0;

	Storage(bool priority) : writer_priority(priority) {}

	void Read(int id) {
		unique_lock<mutex> lock(mtx);
		waiting_readers++;
		cv.wait(lock, [&]() { return !writing && (!writer_priority || waiting_writers == 0); });
		waiting_readers--;
		readers++;
		lock.unlock();
		{
			lock_guard<mutex> guard(output);
			cout << "Читатель " << id << ": " << value << '\n';
		}
		this_thread::sleep_for(chrono::milliseconds(10));
		lock.lock();
		readers--;
		lock.unlock();
		cv.notify_all();
	}

	void Write(int id) {
		unique_lock<mutex> lock(mtx);
		waiting_writers++;
		cv.wait(lock, [&]() { return !writing && readers == 0 && (writer_priority || waiting_readers == 0); });
		waiting_writers--;
		writing = true;
		lock.unlock();
		value++;
		{
			lock_guard<mutex> guard(output);
			cout << "Писатель " << id << ": " << value << '\n';
		}
		this_thread::sleep_for(chrono::milliseconds(10));
		lock.lock();
		writing = false;
		lock.unlock();
		cv.notify_all();
	}
};

void RunReadersWriters() {
	int r, w, priority, iterations;
	cout << "Читатели, писатели, число операций, приоритет (1 — читатели, 2 — писатели): ";
	if (!(cin >> r >> w >> iterations >> priority) || r < 1 || r > 64 || w < 1 || w > 64 || iterations < 1 || iterations > 1000 || (priority != 1 && priority != 2)) {
		cout << "Некорректные данные\n";
		return;
	}
	Storage storage(priority == 2);
	thread* threads = new thread[r+w];
	for (int i = 0; i < r+w; i++) {
		threads[i] = thread([&, i]() {
			for (int j = 0; j < iterations; j++) {
				if (i < r) storage.Read(i+1);
				else storage.Write(i-r+1);
			}
		});
	}
	for (int i = 0; i < r+w; i++) threads[i].join();
	cout << "Итог: " << storage.value << ", ожидалось: " << w*iterations << '\n';
	delete[] threads;
}
