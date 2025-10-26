// =====================================================
// Example 4: Conditionals (If-Else)
// =====================================================
// 'jar' = if (जर)
// 'tar' = then (तर)
// 'naahi' = else (नाही)

samajh age = 25

bol "Age: "
bol age

// Simple if-else
jar (age >= 18) tar {
    bol "Adult - Can vote!"
} naahi {
    bol "Minor - Cannot vote"
}

// Nested conditionals
samajh marks = 85

jar (marks >= 90) tar {
    bol "Grade: A+"
} naahi {
    jar (marks >= 75) tar {
        bol "Grade: A"
    } naahi {
        jar (marks >= 60) tar {
            bol "Grade: B"
        } naahi {
            bol "Grade: C"
        }
    }
}

// Comparison operators
samajh x = 10
samajh y = 20

jar (x < y) tar {
    bol "x is less than y"
}

jar (x == 10) tar {
    bol "x equals 10"
}

jar (y > 15) tar {
    bol "y is greater than 15"
}
