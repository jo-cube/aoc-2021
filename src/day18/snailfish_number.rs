use std::fmt::{Debug, Display, Formatter};
use std::ops::Add;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Token {
    Open,
    Close,
    Digit(u32),
    Separator,
}

#[derive(Debug, PartialEq, Clone)]
pub(super) struct Number(Vec<Token>);

impl From<&str> for Number {
    fn from(value: &str) -> Self {
        let mut tokens = Vec::new();
        for ch in value.chars() {
            let token = match ch {
                '[' => Some(Token::Open),
                ']' => Some(Token::Close),
                ',' => Some(Token::Separator),
                '0'..='9' => Some(Token::Digit(ch.to_digit(10).unwrap())),
                _ => None,
            };
            if let Some(token) = token {
                tokens.push(token);
            }
        }
        Number(tokens)
    }
}

impl Display for Number {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut string = String::new();
        for token in &self.0 {
            let element = match token {
                Token::Open => "[".to_owned(),
                Token::Close => "]".to_owned(),
                Token::Digit(digit) => digit.to_string(),
                Token::Separator => ",".to_owned(),
            };
            string.push_str(&element);
        }
        write!(f, "{}", string)
    }
}

impl Add for Number {
    type Output = Number;

    fn add(self, rhs: Self) -> Self::Output {
        let mut tokens = Vec::new();
        tokens.push(Token::Open);
        tokens.extend(self.0);
        tokens.push(Token::Separator);
        tokens.extend(rhs.0);
        tokens.push(Token::Close);
        let mut number = Number(tokens);
        number.reduce();
        number
    }
}

impl Number {
    fn get_digit(number: &[Token], ind: usize) -> u32 {
        if let Token::Digit(digit) = number[ind] {
            digit
        } else {
            panic!("invalid digit token")
        }
    }

    fn explode(&mut self, ind: usize) {
        let pair: Box<_> = self.0.splice(ind..(ind + 5), [Token::Digit(0)]).collect();
        let left = Self::get_digit(&pair, 1);
        let right = Self::get_digit(&pair, 3);
        for token in (&mut self.0[..ind]).into_iter().rev() {
            if let Token::Digit(digit) = token {
                *digit += left;
                break;
            }
        }
        for token in &mut self.0[(ind + 1)..] {
            if let Token::Digit(digit) = token {
                *digit += right;
                break;
            }
        }
    }

    fn split(&mut self, ind: usize) {
        let value = Self::get_digit(&self.0, ind);
        let (left, right) = (value >> 1, (value + 1) >> 1);
        let pair = [
            Token::Open,
            Token::Digit(left),
            Token::Separator,
            Token::Digit(right),
            Token::Close,
        ];
        self.0.splice(ind..=ind, pair);
    }

    const N: usize = 4;

    fn reduce_once(&mut self) -> bool {
        let mut depth = 0;
        let mut splittable = false;
        for _ in 0..2 {
            for (ind, token) in self.0.iter().enumerate() {
                match token {
                    Token::Open => {
                        depth += 1;
                    }
                    Token::Close => {
                        if depth > Self::N {
                            self.explode(ind - 4);
                            return true;
                        }
                        depth -= 1;
                    }
                    Token::Digit(digit) => {
                        if splittable && *digit > 9 {
                            self.split(ind);
                            return true;
                        }
                    }
                    Token::Separator => {}
                }
            }
            splittable = true;
        }
        false
    }

    pub fn reduce(&mut self) {
        while self.reduce_once() {}
    }

    pub fn magnitude(&self) -> usize {
        let mut magnitude = 0;
        let mut stack = Vec::new();
        for token in &self.0 {
            match token {
                Token::Open => {}
                Token::Close => {
                    let (right, left) = (stack.pop().unwrap(), stack.pop().unwrap());
                    magnitude = (3 * left + 2 * right) as usize;
                    stack.push(magnitude);
                }
                Token::Digit(digit) => {
                    stack.push((*digit) as usize);
                }
                Token::Separator => {}
            }
        }
        magnitude
    }
}

#[cfg(test)]
mod tests {
    use crate::day18::snailfish_number::Number;

    #[test]
    fn test_serialisation() {
        let input = "[[[[1,3],[5,3]],[[1,3],[8,7]]],[[[4,9],[6,9]],[[8,2],[7,3]]]]";
        let number: Number = input.into();
        assert_eq!(number.to_string(), input);
    }

    #[test]
    fn test_addition() {
        let a: Number = "[1,2]".into();
        let b: Number = "[[3,4],5]".into();
        let sum = a + b;
        let expected: Number = "[[1,2],[[3,4],5]]".into();
        assert_eq!(sum, expected);

        let a: Number = "[[[[4,3],4],4],[7,[[8,4],9]]]".into();
        let b: Number = "[1,1]".into();
        let sum = a + b;
        let expected: Number = "[[[[0,7],4],[[7,8],[6,0]]],[8,1]]".into();
        assert_eq!(sum, expected);
    }

    #[test]
    fn test_explosion() {
        let mut num: Number = "[[3,[2,[1,[7,3]]]],[6,[5,[4,[3,2]]]]]".into();
        let expected: Number = "[[3,[2,[8,0]]],[9,[5,[4,[3,2]]]]]".into();
        num.explode(10);
        assert_eq!(num, expected);
    }

    #[test]
    fn test_split() {
        let mut num: Number = "[[[[0,7],4],[7,[[8,4],9]]],[1,1]]".into();
        let expected: Number = "[[[[0,7],4],[[7,8],[0,[6,7]]]],[1,1]]".into();
        num.explode(16);
        num.split(13);
        num.split(22);
        assert_eq!(num, expected);
    }

    #[test]
    fn test_reduction() {
        let sum: Number = Number::from("[[[0,[4,5]],[0,0]],[[[4,5],[2,6]],[9,5]]]")
            + Number::from("[7,[[[3,7],[4,3]],[[6,3],[8,8]]]]")
            + Number::from("[[2,[[0,8],[3,4]]],[[[6,7],1],[7,[1,6]]]]")
            + Number::from("[[[[2,4],7],[6,[0,5]]],[[[6,8],[2,8]],[[2,1],[4,5]]]]")
            + Number::from("[7,[5,[[3,8],[1,4]]]]")
            + Number::from("[[2,[2,2]],[8,[8,1]]]")
            + Number::from("[2,9]")
            + Number::from("[1,[[[9,3],9],[[9,0],[0,7]]]]")
            + Number::from("[[[5,[7,4]],7],1]")
            + Number::from("[[[[4,2],2],6],[8,7]]");

        let expected: Number = "[[[[8,7],[7,7]],[[8,6],[7,7]]],[[[0,7],[6,6]],[8,7]]]".into();

        assert_eq!(sum, expected);
    }

    #[test]
    fn test_magnitude() {
        let num: Number = "[[1,2],[[3,4],5]]".into();
        assert_eq!(num.magnitude(), 143);

        let num: Number = "[[[[0,7],4],[[7,8],[6,0]]],[8,1]]".into();
        assert_eq!(num.magnitude(), 1384);

        let num: Number = "[[[[1,1],[2,2]],[3,3]],[4,4]]".into();
        assert_eq!(num.magnitude(), 445);

        let num: Number = "[[[[3,0],[5,3]],[4,4]],[5,5]]".into();
        assert_eq!(num.magnitude(), 791);

        let num: Number = "[[[[5,0],[7,4]],[5,5]],[6,6]]".into();
        assert_eq!(num.magnitude(), 1137);

        let num: Number = "[[[[8,7],[7,7]],[[8,6],[7,7]]],[[[0,7],[6,6]],[8,7]]]".into();
        assert_eq!(num.magnitude(), 3488);
    }
}
