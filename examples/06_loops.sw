// =====================================================
// Example 6: Loops
// =====================================================
// 'prati' = for each (प्रति)
// 'madhye' = in/within (मध्ये)
// 'paryant' = while/until (पर्यंत)

// For loop: Print numbers 1 to 5
bol "Count 1 to 5:"
prati i madhye 1..5 {
    bol i
}

// For loop: Print even numbers
bol "Even numbers from 2 to 10:"
prati i madhye 1..5 {
    bol i * 2
}

// While loop
bol "Countdown from 5:"
samajh counter = 5
paryant (counter > 0) {
    bol counter
    counter = counter - 1
}

bol "Blastoff!"

// Sum numbers using a loop
bol "Sum of 1 to 10:"
samajh sum = 0
prati i madhye 1..10 {
    sum = sum + i
}
bol sum
