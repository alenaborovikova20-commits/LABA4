#include <benchmark/benchmark.h>
#include "synchronization.h"

static void BM_Mutex(benchmark::State& state) {
    for (auto _ : state) {
        testMutex(state.range(0), state.range(1), false);
    }
}

static void BM_Semaphore(benchmark::State& state) {
    for (auto _ : state) {
        testSemaphore(state.range(0), state.range(1), false);
    }
}

static void BM_Barrier(benchmark::State& state) {
    for (auto _ : state) {
        testBarrier(state.range(0), state.range(1), false);
    }
}

static void BM_SpinLock(benchmark::State& state) {
    for (auto _ : state) {
        testSpinLock(state.range(0), state.range(1), false);
    }
}

static void BM_SpinWait(benchmark::State& state) {
    for (auto _ : state) {
        testSpinWait(state.range(0), state.range(1), false);
    }
}

static void BM_Monitor(benchmark::State& state) {
    for (auto _ : state) {
        testMonitor(state.range(0), state.range(1), false);
    }
}

BENCHMARK(BM_Mutex)->Args({3, 10000})->UseRealTime();
BENCHMARK(BM_Semaphore)->Args({3, 10000})->UseRealTime();
BENCHMARK(BM_Barrier)->Args({3, 10000})->UseRealTime();
BENCHMARK(BM_SpinLock)->Args({3, 10000})->UseRealTime();
BENCHMARK(BM_SpinWait)->Args({3, 10000})->UseRealTime();
BENCHMARK(BM_Monitor)->Args({3, 10000})->UseRealTime();

BENCHMARK_MAIN();