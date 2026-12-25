#include <iostream>
#include <vector>

int main() {
    std::vector<int> numbers = {1, 2, 3};
    for (int n : numbers) {
        if (n == 1) numbers.push_back(4);
        std::cout << n << "\n";
    }
}
