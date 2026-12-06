use std::{
    collections::HashSet,
    iter::{Enumerate, Peekable},
    str::Chars,
};

use itertools::Itertools;

type Int = u8;

#[derive(Debug, PartialEq)]
enum Token {
    Open,
    Closed,
    Mult,
    Div,
    Arrow,
    Oct,
    Bksp,
    Number(Int),
}

#[derive(Debug)]
struct Span {
    start: usize,
    end: usize,
    token: Token,
}

impl Span {
    fn single(token: Token, pos: usize) -> Span {
        Span {
            start: pos,
            end: pos + 1,
            token,
        }
    }
}

#[derive(Debug)]
struct Tokenizer<'a> {
    input: &'a str,
    chars: Enumerate<Chars<'a>>,
}

impl<'a> Tokenizer<'a> {
    fn new(input: &'a str) -> Self {
        Tokenizer {
            input,
            chars: input.chars().enumerate(),
        }
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = Span;

    fn next(&mut self) -> Option<Self::Item> {
        use Token::*;

        let (current, ch) = self.chars.next()?;

        let token = match ch {
            ' ' => self.next()?,
            '[' => Span::single(Open, current),
            ']' => Span::single(Closed, current),
            '*' => Span::single(Mult, current),
            '/' => Span::single(Div, current),
            '0'..='9' => Span::single(Number(ch.to_digit(10).unwrap() as Int), current),
            '-' if self.input.get(current..(current + 2)) == Some("->") => {
                self.chars.next();

                Span {
                    token: Arrow,
                    start: current,
                    end: current + 2,
                }
            }
            'o' if self.input.get(current..(current + 3)) == Some("oct") => {
                self.chars.next();
                self.chars.next();

                Span {
                    token: Oct,
                    start: current,
                    end: current + 3,
                }
            }
            'b' if self.input.get(current..(current + 4)) == Some("bksp") => {
                self.chars.next();
                self.chars.next();
                self.chars.next();

                Span {
                    token: Bksp,
                    start: current,
                    end: current + 4,
                }
            }
            _ => panic!("{}", ch),
        };

        Some(token)
    }
}

struct Parser<'a> {
    tokens: Peekable<Tokenizer<'a>>,
}

impl<'a> Parser<'a> {
    fn new(tokenizer: Tokenizer<'a>) -> Self {
        Parser {
            tokens: tokenizer.peekable(),
        }
    }

    fn to_commands(&'a mut self) -> Commands<'a> {
        Commands { parser: self }
    }
}

#[derive(Debug, Clone, Copy)]
enum Command {
    Append(Int),
    Mult(Int),
    Div(Int),
    Replace(Int, Int),
    Octal,
    Backspace,
}

fn to_digits(state: usize) -> Vec<u8> {
    state
        .to_string()
        .chars()
        .map(|x| x.to_digit(10).unwrap() as u8)
        .collect()
}

fn from_digits(digits: Vec<u8>) -> usize {
    if digits.len() == 0 {
        return 0;
    }
    let out_str: String = digits
        .into_iter()
        .map(|x| char::from_digit(x as u32, 10).unwrap())
        .collect();
    out_str.parse().unwrap()
}

impl Command {
    fn apply(&self, state: usize) -> usize {
        use Command::*;

        match self {
            Mult(x) => state * (*x as usize),
            Div(x) => state / (*x as usize),
            Append(x) => {
                if state == 0 {
                    *x as usize
                } else {
                    let mut digits = to_digits(state);
                    digits.push(*x as u8);
                    from_digits(digits)
                }
            }
            Backspace => {
                let mut digits = to_digits(state);
                digits.pop();
                from_digits(digits)
            }
            Replace(x, y) => {
                let mut digits = to_digits(state);
                let all_pos: Vec<_> = digits
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| item == &x)
                    .map(|(pos, _)| pos)
                    .collect();
                for pos in all_pos {
                    digits[pos] = *y;
                }
                from_digits(digits)
            }
            Octal => format!("{:o}", state).parse().unwrap(),
        }
    }
}

struct Commands<'a> {
    parser: &'a mut Parser<'a>,
}

impl<'a> Iterator for Commands<'a> {
    type Item = Command;

    fn next(&mut self) -> Option<Self::Item> {
        use Token::*;

        let span1 = self.parser.tokens.next()?;
        let span2 = self.parser.tokens.next()?;
        let span3 = self.parser.tokens.next()?;

        let command = match (span1.token, span2.token, span3.token) {
            (Open, Bksp, Closed) => Command::Backspace,
            (Open, Oct, Closed) => Command::Octal,
            (Open, Number(x), Closed) => Command::Append(x),
            (Open, two, three) => {
                let span4 = self.parser.tokens.next()?;
                match (two, three, span4.token) {
                    (Mult, Number(x), Closed) => Command::Mult(x),
                    (Div, Number(x), Closed) => Command::Div(x),
                    (Number(x), Arrow, Number(y)) => {
                        let span5 = self.parser.tokens.next()?;
                        if span5.token == Closed {
                            Command::Replace(x, y)
                        } else {
                            return None;
                        }
                    }
                    _ => return None,
                }
            }
            _ => return None,
        };

        Some(command)
    }
}

fn eval_str(input: &str) -> usize {
    let tokenizer = Tokenizer::new(input);
    let mut parser = Parser::new(tokenizer);
    let commands: Vec<_> = parser.to_commands().collect();

    let mut state = 0;
    for command in commands {
        state = command.apply(state);
    }
    state
}

fn eval(commands: &[&Command]) -> usize {
    let mut state = 0;
    for command in commands {
        state = command.apply(state);
    }
    state
}

fn day05a(input: &str) -> usize {
    let tokenizer = Tokenizer::new(input);
    let mut parser = Parser::new(tokenizer);

    let commands_available: Vec<_> = parser.to_commands().collect();

    let mut found = HashSet::new();
    for lol in itertools::repeat_n(commands_available.iter(), 3).multi_cartesian_product() {
        let evaled = eval(&lol);
        found.insert(evaled);
    }

    found.into_iter().sum()
}

fn day05b(input: &str) -> usize {
    let tokenizer = Tokenizer::new(input);
    let mut parser = Parser::new(tokenizer);

    let commands_available: Vec<_> = parser.to_commands().collect();

    // we just need solutions, not the how. So if we get to a number we don't care how we got there. Just continue from it.
    let mut options = vec![false; 10000];
    let mut new_numbers = vec![0];

    while let Some(number) = new_numbers.pop() {
        for cmd in commands_available.iter() {
            let new_number = cmd.apply(number);
            if new_number > 9999 {
                continue;
            }
            if options[new_number] == false {
                new_numbers.push(new_number);
                options[new_number] = true
            }
        }
    }

    options
        .iter()
        .enumerate()
        .filter_map(|(i, flag)| if *flag { Some(i) } else { None })
        .sum()
}

#[test]
fn tokenizer_test() {
    let data = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let tokenizer = Tokenizer::new(data);

    let out: Vec<_> = tokenizer.map(|span| &data[span.start..span.end]).collect();
    // panic!("{:?}", out);
}

#[test]
fn to_commands() {
    let data = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let tokenizer = Tokenizer::new(data);
    let mut parser = Parser::new(tokenizer);

    let out: Vec<_> = parser.to_commands().collect();
}

#[test]
fn eval_test() {
    assert_eq!(1, eval_str("[9][oct][bksp]"));
    assert_eq!(2, eval_str("[9][/2][/2]"));
    assert_eq!(4, eval_str("[9][/2]"));
    assert_eq!(5, eval_str("[9][oct][/2]"));
    assert_eq!(13, eval_str("[9][oct][oct]"));
    assert_eq!(36, eval_str("[9][/2][*9]"));
    assert_eq!(89, eval_str("[9][*9][1->9]"));
    assert_eq!(119, eval_str("[9][oct][9]"));
}

#[test]
fn day05a_test() {
    assert_eq!(4268, day05a("[9] [*9] [/2] [1->9] [oct] [bksp]"));
    let input = std::fs::read_to_string("./data/day05.txt").unwrap();
    assert_eq!(15355, day05a(input.trim()));
}

#[test]
fn day05b_test() {
    assert_eq!(35332647, day05b("[9] [*9] [/2] [1->9] [oct] [bksp]"));
    let input = std::fs::read_to_string("./data/day05.txt").unwrap();
    assert_eq!(43548514, day05b(input.trim()));
}
