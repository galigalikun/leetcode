#include <iostream>
#include <thread>
#include <functional>
#include <mutex>
#include <condition_variable>

using namespace std;

class FizzBuzz {
private:
    int n;
    int current = 1;
    mutex mtx;
    condition_variable cv;

public:
    FizzBuzz(int n) {
        this->n = n;
    }

    // printFizz() outputs "fizz".
    void fizz(function<void()> printFizz) {
        while (true) {
            unique_lock<mutex> lock(mtx);
            cv.wait(lock, [this]() { return current > n || (current % 3 == 0 && current % 5 != 0); });
            if (current > n) break;
            printFizz();
            current++;
            cv.notify_all();
        }
    }

    // printBuzz() outputs "buzz".
    void buzz(function<void()> printBuzz) {
        while (true) {
            unique_lock<mutex> lock(mtx);
            cv.wait(lock, [this]() { return current > n || (current % 5 == 0 && current % 3 != 0); });
            if (current > n) break;
            printBuzz();
            current++;
            cv.notify_all();
        }
    }

    // printFizzBuzz() outputs "fizzbuzz".
    void fizzbuzz(function<void()> printFizzBuzz) {
        while (true) {
            unique_lock<mutex> lock(mtx);
            cv.wait(lock, [this]() { return current > n || (current % 3 == 0 && current % 5 == 0); });
            if (current > n) break;
            printFizzBuzz();
            current++;
            cv.notify_all();
        }
    }

    // printNumber(x) outputs "x", where x is an integer.
    void number(function<void(int)> printNumber) {
        while (true) {
            unique_lock<mutex> lock(mtx);
            cv.wait(lock, [this]() { return current > n || (current % 3 != 0 && current % 5 != 0); });
            if (current > n) break;
            printNumber(current);
            current++;
            cv.notify_all();
        }
    }
};

int main() {
    auto f = new FizzBuzz(15);
    thread t1(&FizzBuzz::fizz, f, [](){cout << "fizz" << endl;});
    thread t2(&FizzBuzz::buzz, f, [](){cout << "buzz" << endl;});
    thread t3(&FizzBuzz::fizzbuzz, f, [](){cout << "fizzbuzz" << endl;});
    thread t4(&FizzBuzz::number, f, [](int i){cout << i << endl;});
    t1.join();
    t2.join();
    t3.join();
    t4.join();
    
    delete f;
    return 0;
}
