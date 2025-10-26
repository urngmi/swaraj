// =====================================================
// Example 9: Complete Demo
// =====================================================
// This example combines multiple features of Swaraj

bol "=== Swaraj Complete Demo ==="
bol ""

// 1. Variables
bol "--- Variables ---"
samajh language = "Swaraj"
samajh version = 1
bol language
bol version
bol ""

// 2. Arithmetic
bol "--- Arithmetic ---"
samajh x = 15
samajh y = 7
bol x + y
bol x * y
bol ""

// 3. Functions
bol "--- Functions ---"
kaarya cube(n: puranaank): puranaank {
    dya n * n * n
}
bol "Cube of 3:"
bol cube(3)
bol ""

// 4. Conditionals
bol "--- Conditionals ---"
samajh temperature = 25
jar (temperature > 30) tar {
    bol "Hot"
} naahi {
    jar (temperature > 20) tar {
        bol "Pleasant"
    } naahi {
        bol "Cold"
    }
}
bol ""

// 5. Loops
bol "--- For Loop ---"
prati i madhye 1..5 {
    bol i
}
bol ""

// 6. Recursion
bol "--- Recursion (Factorial) ---"
kaarya fact(n: puranaank): puranaank {
    jar (n <= 1) tar {
        dya 1
    } naahi {
        dya n * fact(n - 1)
    }
}
bol "5! = "
bol fact(5)
bol ""

// 7. Lists
bol "--- Lists ---"
samajh data = [100, 200, 300]
bol data[0]
bol data[1]
bol data[2]
bol ""

// 8. Complex Example: Sum of squares
bol "--- Sum of Squares (1 to 5) ---"
kaarya sum_of_squares(): puranaank {
    samajh total = 0
    prati i madhye 1..5 {
        total = total + (i * i)
    }
    dya total
}
bol sum_of_squares()

bol ""
bol "=== Demo Complete! ==="
