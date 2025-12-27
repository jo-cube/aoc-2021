use crate::day24::alu::{read_monad, AluBlock, Register, Registers};
use std::collections::HashSet;

const MODEL_SIZE: usize = 14;

pub fn solution<const LARGEST: bool>(reader: impl Iterator<Item=impl AsRef<str>>) -> usize {
    let monad = read_monad(reader);
    let mut memo: HashSet<(Registers, usize)> = HashSet::new();

    solve::<LARGEST>(&mut memo, &monad, [0; 4], 0, 0).unwrap()
}

fn solve<const LARGEST: bool>(
    memo: &mut HashSet<(Registers, usize)>,
    monad: &Vec<AluBlock>,
    regs: Registers,
    step: usize,
    model_num: usize,
) -> Option<usize> {
    if step == MODEL_SIZE {
        return if regs[Register::Z as usize] == 0 {
            Some(model_num)
        } else {
            None
        };
    }

    if memo.contains(&(regs, step)) {
        return None;
    }

    for i in 0..9 {
        let mut updated_regs = regs.clone();
        let val = if LARGEST { 9 - i } else { i + 1 };
        
        updated_regs[0] = val as i64;
        monad[step](&mut updated_regs);
        
        match solve::<LARGEST>(memo, monad, updated_regs, step + 1, model_num * 10 + val) {
            Some(model_num) => return Some(model_num),
            None => {}
        }
    }

    memo.insert((regs, step));
    None
}
