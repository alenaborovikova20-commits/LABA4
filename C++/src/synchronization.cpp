#include "synchronization.h"
#include <iostream>
#include <mutex>

#include <thread>

#include <chrono>
#include <vector>
#include <cstdint>
#include <atomic>
#include <condition_variable>

using namespace std;

void testMutex(int threadCount, int iterations, bool printResult){
    mutex mtx;
    int64_t counter = 0;
    vector<thread> threads;

    auto start = chrono::steady_clock::now();

    for (int i = 0; i < threadCount; i++){
        threads.emplace_back([&](){
            for (int j = 0; j < iterations; j++){
                lock_guard<mutex> lock(mtx);
                counter++;
            }
        });
    }

    for (auto& t : threads){
        t.join();
    }

    auto end = chrono::steady_clock::now();

    auto duration = chrono::duration_cast<chrono::microseconds>(end - start);

    if (printResult){
        cout << "\nMutex" << endl;
        cout << "Ожидаемое значение: " << int64_t(threadCount) * iterations << endl;
        cout << "Полученное значение: " << counter << endl;
        cout << "Время выполнения: " << duration.count() << " мкс" << endl;
    }
}

void testSemaphore(int threadCount, int iterations, bool printResult){
    mutex sem_mutex;
    condition_variable sem_cv;
    bool available = true;
    int64_t counter = 0;
    vector<thread> threads;

    auto start = chrono::steady_clock::now();
    for (int i = 0; i < threadCount; i++){
        threads.emplace_back([&](){
            for (int j = 0; j < iterations; j++){
                {
                    unique_lock<mutex> lock(sem_mutex);
                    sem_cv.wait(lock, [&](){ return available; });
                    available = false;
                }
                counter++;
                {
                    lock_guard<mutex> lock(sem_mutex);
                    available = true;
                }
                sem_cv.notify_one();
            }
        });
    }

    for (auto& t : threads){
        t.join();
    }

    auto end = chrono::steady_clock::now();

    auto duration = chrono::duration_cast<chrono::microseconds>(end - start);

    if (printResult){
        cout << "\nSemaphore" << endl;
        cout << "Ожидаемое значение: " << int64_t(threadCount) * iterations << endl;
        cout << "Полученное значение: " << counter << endl;
        cout << "Время выполнения: " << duration.count() << " мкс" << endl;
    }

}

void testBarrier(int threadCount, int iterations, bool printResult){
    mutex barrier_mutex;
    condition_variable barrier_cv;
    int arrived = 0, generation = 0;

    vector<int64_t> counters(threadCount, 0);
    vector<thread> threads;

    auto start = chrono::steady_clock::now();

    for (int i = 0; i < threadCount; i++){
        threads.emplace_back([&, i](){
            for (int j = 0; j < iterations; j++){
                counters[i]++;
                unique_lock<mutex> lock(barrier_mutex);
                int current = generation;
                if (++arrived == threadCount) {
                    arrived = 0;
                    generation++;
                    barrier_cv.notify_all();
                } else {
                    barrier_cv.wait(lock, [&](){ return generation != current; });
                }
            }
        });
    }

    for (auto& t : threads) {
        t.join();
    }

    auto end = chrono::steady_clock::now();

    int64_t counter = 0;

    for (auto value : counters){
        counter += value;
    }
    auto duration = chrono::duration_cast<chrono::microseconds>(end - start);

    if (printResult){
        cout << "\nBarrier" << endl;
        cout << "Ожидаемое значение: " << int64_t(threadCount) * iterations << endl;
        cout << "Полученное значение: " << counter << endl;
        cout << "Время выполнения: " << duration.count() << " мкс" << endl;
    }

}

void testSpinLock(int threadCount, int iterations, bool printResult){
    atomic_flag flag = ATOMIC_FLAG_INIT;
    int64_t counter = 0;
    vector<thread> threads;

    auto start = chrono::steady_clock::now();

    for (int i = 0; i < threadCount; i++){
        threads.emplace_back([&](){
            for (int j = 0; j < iterations; j++){
                while(flag.test_and_set(memory_order_acquire)){
                }
                counter++;

                flag.clear(memory_order_release);
            }
        });
    }

    for (auto& t : threads){
        t.join();
    }

    auto end = chrono::steady_clock::now();
    auto duration = chrono::duration_cast<chrono::microseconds>(end - start);

    if (printResult){
        cout << "\nSpinLock" << endl;
        cout << "Ожидаемое значение: " << int64_t(threadCount) * iterations << endl;
        cout << "Полученное значение: " << counter << endl;
        cout << "Время выполнения: " << duration.count() << " мкс" << endl;
    }
}

void testSpinWait(int threadCount, int iterations, bool printResult){
    atomic<bool> busy(false);
    int64_t counter = 0;
    vector<thread> threads;

    auto start = chrono::steady_clock::now();

    for (int i = 0; i < threadCount; i++){
        threads.emplace_back([&]() {
            for (int j = 0; j < iterations; j++){
                while (true){
                    while (busy.load(memory_order_relaxed)){
                        this_thread::yield();
                    }

                    bool expected = false;

                    if (busy.compare_exchange_weak(expected, true, memory_order_acquire, memory_order_relaxed)){
                        break;
                    }
                }

                counter++;

                busy.store(false, memory_order_release);
            }
        });
    }

    for (auto& t : threads){
        t.join();
    }

    auto end = chrono::steady_clock::now();

    auto duration = chrono::duration_cast<chrono::microseconds>(end - start);

    if (printResult){
        cout << "\nSpinWait" << endl;
        cout << "Ожидаемое значение: " << int64_t(threadCount) * iterations << endl;
        cout << "Полученное значение: " << counter << endl;
        cout << "Время выполнения: " << duration.count() << " мкс" << endl;
    }
}

class Monitor {
private:
    mutex mtx;
    condition_variable cv;
    bool busy = false;
    int64_t counter = 0;

public:
    void increment() {
        unique_lock<mutex> lock(mtx);

        cv.wait(lock, [&]() {
            return !busy;
        });

        busy = true;
        lock.unlock();

        counter++;

        lock.lock();
        busy = false;
        lock.unlock();

        cv.notify_one();
    }

    int64_t getCounter() const {
        return counter;
    }
};

void testMonitor(int threadCount, int iterations, bool printResult){
    Monitor monitor;
    vector<thread> threads;

    auto start = chrono::steady_clock::now();

    for (int i = 0; i < threadCount; i++) {
        threads.emplace_back([&]() {
            for (int j = 0; j < iterations; j++) {
                monitor.increment();
            }
        });
    }

    for (auto& t : threads) {
        t.join();
    }

    auto end = chrono::steady_clock::now();

    auto duration = chrono::duration_cast<chrono::microseconds>(end - start);

    if (printResult){
        cout << "\nMonitor" << endl;
        cout << "Ожидаемое значение: " << int64_t(threadCount) * iterations << endl;
        cout << "Полученное значение: " << monitor.getCounter() << endl;
        cout << "Время выполнения: " << duration.count() << " мкс" << endl;
    }
}