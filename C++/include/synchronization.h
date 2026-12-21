#pragma once

void testMutex(int threadCount, int iterations, bool printResult = true);
void testSemaphore(int threadCount, int iterations, bool printResult = true);
void testBarrier(int threadCount, int iterations, bool printResult = true);
void testSpinLock(int threadCount, int iterations, bool printResult = true);
void testSpinWait(int threadCount, int iterations, bool printResult = true);
void testMonitor(int threadCount, int iterations, bool printResult = true);