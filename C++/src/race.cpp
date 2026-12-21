#include "race.h"
#include <random>
#include <chrono>
#include <vector>
#include <thread>
#include <mutex>
#include <string>
#include <iostream>

using namespace std;

mutex outputMutex;

void raceWorker(int id, int symbolCount){
    random_device rd;
    mt19937 gen(rd());
    uniform_int_distribution<int> dist(33, 126);

    for (int i = 0; i < symbolCount; i++){
        char symbol = static_cast<char>(dist(gen));
        {
            lock_guard<mutex> lock(outputMutex);
            cout << "Поток " << id << ": " << symbol << endl;
        }
        this_thread::sleep_for(chrono::milliseconds(10));
    }
}


void runRace(int threadCount, int symbolCount){
    vector<thread> threads;

    auto start = chrono::steady_clock::now();

    for (int i = 0; i < threadCount; i++){
        threads.emplace_back(raceWorker, i + 1, symbolCount);
    }

    for (auto& t : threads){
        t.join();
    }

    auto end = chrono::steady_clock::now();

    auto duration = chrono::duration_cast<chrono::microseconds>(end - start);
    cout << "\nВремя выполнения: " << duration.count() << " мкс" << endl;
}