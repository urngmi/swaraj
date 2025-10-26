// =====================================================
// Example 7: Recursion
// =====================================================
// Functions can call themselves - this is recursion!

// Factorial using recursion
// factorial(5) = 5 * 4 * 3 * 2 * 1 = 120
kaarya factorial(n: puranaank): puranaank {
    jar (n <= 1) tar {
        dya 1
    } naahi {
        dya n * factorial(n - 1)
    }
}

bol "Factorial of 5:"
bol factorial(5)

bol "Factorial of 7:"
bol factorial(7)

// Fibonacci sequence using recursion
// 0, 1, 1, 2, 3, 5, 8, 13, 21...
kaarya fibonacci(n: puranaank): puranaank {
    jar (n <= 1) tar {
        dya n
    } naahi {
        dya fibonacci(n - 1) + fibonacci(n - 2)
    }
}

bol "Fibonacci numbers:"
prati i madhye 0..10 {
    bol fibonacci(i)
}

// Power function using recursion
// power(2, 3) = 2 * 2 * 2 = 8
kaarya power(base: puranaank, exp: puranaank): puranaank {
    jar (exp == 0) tar {
        dya 1
    } naahi {
        dya base * power(base, exp - 1)
    }
}

bol "2 to the power of 5:"
bol power(2, 5)
