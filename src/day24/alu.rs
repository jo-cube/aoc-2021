use std::str::FromStr;

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Register {
    W = 0,
    X = 1,
    Y = 2,
    Z = 3,
}

impl FromStr for Register {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "w" => Ok(Register::W),
            "x" => Ok(Register::X),
            "y" => Ok(Register::Y),
            "z" => Ok(Register::Z),
            _ => Err(format!("invalid register : {}", s)),
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum Operand {
    Variable(Register),
    Literal(i64),
}

impl Operand {
    fn from_str(s: &str) -> Self {
        if let Ok(reg) = s.parse::<Register>() {
            Operand::Variable(reg)
        } else {
            Operand::Literal(s.parse::<i64>().expect("invalid literal"))
        }
    }

    fn eval(&self, regs: &[i64; 4]) -> i64 {
        match self {
            Operand::Variable(r) => regs[*r as usize],
            Operand::Literal(v) => *v,
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum Operation {
    Add(Register, Operand),
    Mul(Register, Operand),
    Div(Register, Operand),
    Mod(Register, Operand),
    Eql(Register, Operand),
}

pub type Registers = [i64; 4];

pub type AluBlock = Box<dyn Fn(&mut [i64; 4])>;

fn compile_alu_program(program_lines: &Vec<String>) -> AluBlock {
    let mut program = Vec::new();

    for line in program_lines {
        let parts: Vec<&str> = line.split_whitespace().collect();

        let target = parts[1].parse::<Register>().unwrap();

        let op = match parts[0] {
            "add" => Operation::Add(target, Operand::from_str(parts[2])),
            "mul" => Operation::Mul(target, Operand::from_str(parts[2])),
            "div" => Operation::Div(target, Operand::from_str(parts[2])),
            "mod" => Operation::Mod(target, Operand::from_str(parts[2])),
            "eql" => Operation::Eql(target, Operand::from_str(parts[2])),
            _ => panic!("unknown instruction"),
        };

        program.push(op);
    }

    Box::new(move |regs: &mut [i64; 4]| {
        for instruction in &program {
            match instruction {
                Operation::Add(a, b) => regs[*a as usize] += b.eval(regs),
                Operation::Mul(a, b) => regs[*a as usize] *= b.eval(regs),
                Operation::Div(a, b) => {
                    let val = b.eval(regs);
                    if val != 0 { regs[*a as usize] /= val; } else { panic!("division by zero") }
                }
                Operation::Mod(a, b) => {
                    let val = b.eval(regs);
                    if val != 0 { regs[*a as usize] %= val; } else { panic!("modulo by zero") }
                }
                Operation::Eql(a, b) => {
                    regs[*a as usize] = if regs[*a as usize] == b.eval(regs) { 1 } else { 0 };
                }
            }
        }
    })
}

pub fn read_monad(reader: impl Iterator<Item=impl AsRef<str>>) -> Vec<AluBlock> {
    let lines: Vec<String> = reader.map(|it| it.as_ref().to_owned()).collect();
    lines
        .split(|it| it.contains("inp"))
        .filter(|slice| !slice.is_empty())
        .map(|slice| slice.to_vec())
        .collect::<Vec<Vec<String>>>()
        .iter().map(compile_alu_program)
        .collect::<Vec<AluBlock>>()
}

#[cfg(test)]
mod tests {
    use crate::day24::alu::read_monad;
    use crate::utils::read_multiline_string;

    #[test]
    fn sample_test() {
        let input = "
            inp w
            add z w
            mod z 2
            div w 2
            add y w
            mod y 2
            div w 2
            add x w
            mod x 2
            div w 2
            mod w 2
        ";

        let program = &read_monad(read_multiline_string(input))[0];
        let mut regs = [10, 0, 0, 0];
        program(&mut regs);
        assert_eq!(regs, [1, 0, 1, 0]);
    }
}
