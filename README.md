## TODO 
<<<<<<< HEAD
- [ ] Implement interactive input: prompt the user for a character whenever `,` is encountered, instead of requiring pre-supplied input.
- [ ] Clear button
=======
1. Add screenshot + 
2. Asks for input when a `,` is parsed, already given
3. Clear button
>>>>>>> 716206e (readme todo)

# Brainfucker

A simple Brainfuck interpreter web app built with Rust and Axum.

## Features
- Run Brainfuck code from a browser UI
- Provide program input (stdin) for `,` instructions
- Shows program output or interpreter errors
- Submit with the **Run** button or `Ctrl+Enter` / `Cmd+Enter`

## Tech Stack
- **Rust** (2024 edition)
- **Axum** for the web server
- **Tokio** async runtime
- **tower-http** for serving static files
- Vanilla HTML/CSS/JS frontend

## Getting Started

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (with Cargo)

### Run locally
```bash
cargo run
```

Then open http://127.0.0.1:3000 in your browser.

## Usage
1. Enter Brainfuck code in the code textarea.
2. (Optional) Enter input in the stdin field for programs that use `,`.
3. Click **Run** (or press `Ctrl+Enter` / `Cmd+Enter`).
4. The output (or an error) appears below the form.

## Notes
- The interpreter uses a 30,000-cell tape.
- Basic safety checks are included (pointer overflow/underflow, unmatched brackets, loop limit).
