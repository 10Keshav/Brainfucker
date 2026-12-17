const MAX_LOOP_ITERATIONS: usize = 10_000_000;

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
                let open = stack.pop().ok_or("Unmatched Closing Bracket")?;
                map[open] = i;
                map[i] = open;
            }
            _ => {}
        }
    }
    if !stack.is_empty() {
        return Err("Unmatched Opening Bracket".to_string());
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
                    return Err("Index Overflow".to_string());
                }
                dp += 1;
            }
            b'<' => {
                if dp == 0 {
                    return Err("Index Underflow".to_string());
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
                if loop_cnt[bracket_map[pc]] > MAX_LOOP_ITERATIONS {
                    return Err("Too many loops".to_string());
                }
                pc = bracket_map[pc];
            }
            _ => {}
        }
        pc += 1;
    }
    Ok(res)
}
