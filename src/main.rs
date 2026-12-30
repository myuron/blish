use std::{io::{Write, stdin, stdout}, process::Command};

fn main() {
    loop {
        // display the prompt
        print!("> ");
        stdout().flush().unwrap();

        // read from stdin
        let mut prompt = String::new();
        stdin().read_line(&mut prompt).unwrap();

        let split_prompt: Vec<String> = prompt
            .trim()
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();

        println!("{:?}", split_prompt);
    }
}
