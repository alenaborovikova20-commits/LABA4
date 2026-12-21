CXX = g++
CXXFLAGS = -std=c++17 -Wall -Wextra -pthread -O2 -Iinclude

SRC = src/main.cpp src/race.cpp src/synchronization.cpp \
      src/trainings.cpp src/readers_writers.cpp

TARGET = lab4
BENCH_TARGET = bench_lab4

all:
	@echo "Сборка программы..."
	$(CXX) $(CXXFLAGS) $(SRC) -o $(TARGET)

run: all
	./$(TARGET)

benchmark:
	@echo "Сборка тестов производительности..."
	$(CXX) $(CXXFLAGS) benchmarks/benchmark.cpp \
	src/synchronization.cpp -o $(BENCH_TARGET) -lbenchmark

bench: benchmark
	./$(BENCH_TARGET) --benchmark_repetitions=5

clean:
	rm -f $(TARGET) $(BENCH_TARGET)

.PHONY: all run benchmark bench clean
