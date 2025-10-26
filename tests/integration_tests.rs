#[cfg(test)]
mod tests {
    use swaraj::run;

    #[test]
    fn test_hello_world() {
        let source = r#"bol "Namaste!""#.to_string();
        assert!(run(source).is_ok());
    }

    #[test]
    fn test_variable_declaration() {
        let source = r#"
            samajh x = 42
            bol x
        "#.to_string();
        assert!(run(source).is_ok());
    }

    #[test]
    fn test_arithmetic() {
        let source = r#"
            samajh a = 10
            samajh b = 20
            samajh c = a + b
            bol c
        "#.to_string();
        assert!(run(source).is_ok());
    }

    #[test]
    fn test_function_call() {
        let source = r#"
            kaarya add(x: puranaank, y: puranaank): puranaank {
                dya x + y
            }
            samajh result = add(5, 10)
            bol result
        "#.to_string();
        assert!(run(source).is_ok());
    }

    #[test]
    fn test_conditional() {
        let source = r#"
            samajh x = 15
            jar (x > 10) tar {
                bol "big"
            } naahi {
                bol "small"
            }
        "#.to_string();
        assert!(run(source).is_ok());
    }

    #[test]
    fn test_for_loop() {
        let source = r#"
            prati i madhye 1..3 {
                bol i
            }
        "#.to_string();
        assert!(run(source).is_ok());
    }

    #[test]
    fn test_recursion() {
        let source = r#"
            kaarya factorial(n: puranaank): puranaank {
                jar (n == 0) tar {
                    dya 1
                } naahi {
                    dya n * factorial(n - 1)
                }
            }
            samajh result = factorial(5)
            bol result
        "#.to_string();
        assert!(run(source).is_ok());
    }

    #[test]
    fn test_list_operations() {
        let source = r#"
            samajh numbers = [1, 2, 3, 4, 5]
            samajh first = numbers[0]
            bol first
        "#.to_string();
        assert!(run(source).is_ok());
    }
}
