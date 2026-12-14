// use std::io::{self, Write};

const MAX_INSTRUCTIONS: usize = 10_000_000;

fn build_bracket_map(program: &str) -> Result<Vec<usize>, String> {
    let bytes = program.as_bytes();
    let len = bytes.len();
    let mut map = vec![0usize; len];
    let mut stack: Vec<usize> = Vec::new();

    for i in 0..len {
        match bytes[i] {
            b'[' => {
                stack.push(i);
            }
            b']' => {
                let open = stack.pop().ok_or("unmatched closing bracket")?;
                map[open] = i;
                map[i] = open;
            }
            _ => {}
        }
    }
    if !stack.is_empty() {
        return Err("unmatched opening bracket".to_string());
    }
    Ok(map)
}
/*
++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.>++.
*/
pub fn interpret(program: &str, input: &str) -> Result<String, String> {
    let mut tape = [0u8; 30_000];
    let mut dp: usize = 0;
    let mut pc: usize = 0;

    let bracket_map = build_bracket_map(program)?;
    let bytes = program.as_bytes();

    let mut res = String::new();

    let mut input_iter = input.bytes();

    let mut loop_cnt = vec![0; bytes.len()];

    while pc < bytes.len() {
        match bytes[pc] {
            b'>' => {
                if dp >= tape.len() - 1 {
                    return Err("index overflow".to_string());
                }
                dp += 1;
            }
            b'<' => {
                if dp == 0 {
                    return Err("index underflow".to_string());
                }
                dp -= 1;
            }
            b'+' => tape[dp] = tape[dp].wrapping_add(1),
            b'-' => tape[dp] = tape[dp].wrapping_sub(1),
            // b'.' => print!("{} ", tape[dp] as u8),
            b'.' => res.push(tape[dp] as char),

            b',' => {
                if let Some(byte) = input_iter.next() {
                    tape[dp] = byte;
                }
            }

            b'[' if tape[dp] == 0 => pc = bracket_map[pc],

            b']' if tape[dp] != 0 => {
                loop_cnt[bracket_map[pc]] += 1;
                if loop_cnt[bracket_map[pc]] > MAX_INSTRUCTIONS {
                    return Err("infinite loop probably".to_string());
                }
                pc = bracket_map[pc];
            }
            _ => {}
        }
        pc += 1;
    }
    Ok(res)
}

// fn main() {
//     // let program = "++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.>++.";
//     print!("write: ");
//     io::stdout().flush().unwrap();
//
//     let mut program = String::new();
//     io::stdin().read_line(&mut program).expect("helo");
//
//     let mut input = String::new();
//
//     print!("input: ");
//     io::stdout().flush().unwrap();
//
//     io::stdin().read_line(&mut input).expect("helo ip");
//
//     let res = interpret(&program, &input);
//
//     println!("{res:?}");
// }
