// =====================================================
// Example 5: Functions
// =====================================================
// 'kaarya' = function/work (कार्य)
// 'dya' = return/give (द्या)

// Simple function that squares a number
kaarya square(n: puranaank): puranaank {
    dya n * n
}

bol "Square of 5:"
bol square(5)

bol "Square of 12:"
bol square(12)

// Function with multiple parameters
kaarya add(a: puranaank, b: puranaank): puranaank {
    dya a + b
}

bol "10 + 25 = "
bol add(10, 25)

// Function that works with strings
kaarya greet(naam: akshar): akshar {
    dya "Namaste, " + naam
}

bol greet("Maharashtra")
bol greet("Bharat")

// Function with conditionals
kaarya max(a: puranaank, b: puranaank): puranaank {
    jar (a > b) tar {
        dya a
    } naahi {
        dya b
    }
}

bol "Max of 10 and 25:"
bol max(10, 25)
