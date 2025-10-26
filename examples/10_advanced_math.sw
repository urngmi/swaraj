// =====================================================
// Example 10: Advanced Math Examples
// =====================================================

// Check if a number is prime
kaarya is_prime(n: puranaank): puranaank {
    jar (n <= 1) tar {
        dya 0  // false
    }
    
    samajh i = 2
    paryant (i * i <= n) {
        jar (n - (n / i) * i == 0) tar {
            dya 0  // not prime
        }
        i = i + 1
    }
    
    dya 1  // prime
}

bol "Prime numbers up to 20:"
prati i madhye 2..20 {
    jar (is_prime(i) == 1) tar {
        bol i
    }
}

// Greatest Common Divisor (GCD)
kaarya gcd(a: puranaank, b: puranaank): puranaank {
    jar (b == 0) tar {
        dya a
    } naahi {
        dya gcd(b, a - (a / b) * b)
    }
}

bol ""
bol "GCD of 48 and 18:"
bol gcd(48, 18)

// Sum of digits
kaarya sum_digits(n: puranaank): puranaank {
    samajh sum = 0
    samajh num = n
    
    paryant (num > 0) {
        sum = sum + (num - (num / 10) * 10)
        num = num / 10
    }
    
    dya sum
}

bol ""
bol "Sum of digits of 12345:"
bol sum_digits(12345)

// Check if a number is palindrome
kaarya reverse_number(n: puranaank): puranaank {
    samajh rev = 0
    samajh num = n
    
    paryant (num > 0) {
        rev = rev * 10 + (num - (num / 10) * 10)
        num = num / 10
    }
    
    dya rev
}

bol ""
bol "Reverse of 12321:"
bol reverse_number(12321)

bol "Is 12321 a palindrome?"
samajh original = 12321
jar (original == reverse_number(original)) tar {
    bol "Yes!"
} naahi {
    bol "No"
}
