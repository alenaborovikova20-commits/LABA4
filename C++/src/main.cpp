#include <iostream>
#include <limits>

#include "race.h"
#include "synchronization.h"
#include "trainings.h"
#include "readers_writers.h"

using namespace std;

static void runTask1() {
    int threadCount;
    int symbolCount;
    int iterations;

    cout << "\nГонка потоков" << endl;

    cout << "Введите количество потоков: ";
    cin >> threadCount;

    cout << "Введите количество символов: ";
    cin >> symbolCount;

    if (!cin || threadCount <= 0 || threadCount > 128 || symbolCount <= 0){
        cerr << "Некорректные данные" << endl;
        return;}

    runRace(threadCount, symbolCount);
    cout << "\nСравнение примитивов синхронизации" << endl;
    cout << "Введите количество итераций: ";
    cin >> iterations;
    if (!cin || iterations <= 0 || iterations > 1000000){
        cerr << "Некорректные данные" << endl;
        return;}

    testMutex(threadCount, iterations);
    testSemaphore(threadCount, iterations);
    testBarrier(threadCount, iterations);
    testSpinLock(threadCount, iterations);
    testSpinWait(threadCount, iterations);
    testMonitor(threadCount, iterations);
}

static void printMenu() {
    cout << "1. Гонка потоков и примитивы синхронизации\n";
    cout << "2. Многопоточный поиск тренировок\n";
    cout << "3. Задача читателей и писателей\n";
    cout << "0. Выход\n";
    cout << "Выберите задание: ";
}

int main() {
    int choice;

    while (true) {
        printMenu();

        if (!(cin >> choice)) {
            if (cin.eof()) {return 0;}

            cin.clear();
            cin.ignore(numeric_limits<streamsize>::max(), '\n');

            cerr << "Некорректные данные" << endl;
            continue;
        }

        switch (choice) {
            case 1:
                runTask1();
                break;
            case 2:
                RunTrainings();
                break;
            case 3:
                RunReadersWriters();
                break;
            case 0:
                cout << "Завершение работы." << endl;
                return 0;
            default:
                cerr << "Некорректный пункт меню" << endl;
        }
        if (cin.eof()) {return 0;}
        if (cin.fail()) {
            cin.clear();
            cin.ignore(numeric_limits<streamsize>::max(), '\n');
        }
    }
}