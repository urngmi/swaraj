// =====================================================
// Example 8: Lists (Arrays)
// =====================================================
// 'yaadi' = list (यादी)

// Create a list of numbers
samajh numbers = [10, 20, 30, 40, 50]

// Access elements using index (starts from 0)
bol "First element (index 0):"
bol numbers[0]

bol "Second element (index 1):"
bol numbers[1]

bol "Last element (index 4):"
bol numbers[4]

// List of strings
samajh cities = ["Mumbai", "Pune", "Nagpur"]
bol "Cities:"
bol cities[0]
bol cities[1]
bol cities[2]

// Processing list with a loop
samajh scores = [85, 92, 78, 95, 88]
bol "Student Scores:"
prati i madhye 0..4 {
    bol scores[i]
}
