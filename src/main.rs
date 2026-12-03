// BTW NO AI WAS USED HERE

#[repr(u16)]
pub enum Op {
    MOV,
    JMP,
    JMPI,
    INCPC,
    DECPC,
    INCPCI,
    DECPCI,
    // branching
    BLZ,
    BGZ,
    BEZ,
    BNEZ,
    BELZ,
    BEGZ,
    BL,
    BLE,
    BG,
    BGE,
    BE,
    BNE,
    // bitwise arithmetric
    AND,
    NOT,
    OR,
    XOR,
    POPCNT,
    CLZ,
    SHL,
    SHR,
    ROTL,
    ROTR,
    // intermites for ALU in
    ANDI, // arg_b is I
    NOTI,
    ORI,
    XORI,
    POPCNTI,
    SHLI,
    SHRI,
    ROTLI,
    ROTRI,

    PRINT,
    PRINTLN,
    INPUT,
}

use std::env;
use std::fs::read_to_string;
use std::io::Read;
use std::process::exit;

use input_method::input;

// let text: Vec<u8> = std::fs::read(Path::new(&filepath)).expect("Failed to read file!");

pub fn score(buf: &Vec<u8>) -> u64 {
    let mut r: u64 = 0;
    for i in 0..buf.len() {
        r += buf[i] as u64;
    }
    return r;
}

/*
fn parse(lines: Vec<u8>) -> Vec<u16> {
    let r: Vec<u16> = Vec::new();
    let mut buf: Vec<u8> = Vec::new();
    for i in 0..lines.len() {
        buf.push(lines[i]);
        let score = score(&buf);
        match score {
            score("ADD");
            _=> {}
        }
    }
    return r;
}*/

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        /*
        let filename_raw: String = args[1].clone();
        let filename: String = filename_raw.trim().to_string();
        let text: Vec<u8> =
            std::fs::read(std::path::Path::new(&filename)).expect("Failed to read file!");
        */
        let insts: Vec<u16> = vec![0b1111_1000_0000_1111]; // ORI dist_reg 0, reg_a 0, reg_b 170,

        //let insts: Vec<u16> = Vec::new(); // assembler and parser TODO!
        let mut vm_regs: [u64; 16] = [0; 16];
        let mut pc = 0_usize;
        while true {
            let op = insts[pc] & 0b11111;
            let dist_reg = ((insts[pc] & 0b0000_0111_1000_0000) >> 7) as usize;
            let arg_reg_a = ((insts[pc] & 0b0000_0000_0111_1000) >> 3) as usize;
            let arg_reg_b = (insts[pc] & 0b0000_0000_0000_0111) as usize;

            println!("{:b}", op);

            match op {
                0 => {
                    vm_regs[dist_reg] = vm_regs[arg_reg_a];
                }
                1 => {
                    // todo! continue like any other simple dispatcher for a vm
                }
                _ => unsafe {
                    std::hint::unreachable_unchecked();
                },
            }
        }
    } else {
        println!("provide filename as arg!");
        exit(0);
    }
}
