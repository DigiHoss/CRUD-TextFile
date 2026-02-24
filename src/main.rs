// A cli based rust app that performs CRUD (Create, Read, Update, Delete) on a plain text file

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};

const FILE_PATH: &str = "text.txt";

fn main() {

    loop {
        println!("\n---------- Text File CRUD Menu ----------");
        println!("1. Create (overwrite)");
        println!("2. Read");
        println!("3. Update Line");
        println!("4. Delete Line");
        println!("5. Exit");
    

    match input("Choose an option : ").as_str() {
        "1" => {
            let content: String = input("Enter new content: ");
            fs::write(FILE_PATH, content + "\n").expect("Failed write to file");

            println!("File overwritten !");
        }

        "2" => {
            if let Ok(file) = File::open(FILE_PATH) {
                println!("File content: ");
                for (i, line) in BufReader::new(file).lines().enumerate() {
                    println!("{}: {}", i+1, line.unwrap());
                }
            } else {
                println!("File not found");
            }
        }
        "3" => {
            let line_no = input("Line to update: ").parse::<usize>().unwrap_or(0);
            let next_text = input("New Content : ");
            update_line(line_no, &next_text);
        }

        "4" => {
            let line_no = input("Line to delete: ").parse::<usize>().unwrap_or(0);
            delete_line(line_no);
        }
        "5" => {
            println!("Good Bye !");
            return;
        }

        _  => {
            println!("Choice does not valid !");
        }
    }
    }   
}


fn input(prompt: &str) -> String {
    let mut input: String = String::new();
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}

fn update_line(n: usize, text: &str) {
    let file = OpenOptions::new()
            .read(true)
            .open(FILE_PATH);
    if let Ok(file) = file {
        let mut lines: Vec<String> = BufReader::new(file)
            .lines()
            .map(|l| l.unwrap())
            .collect();
        if n > 0 && n <= lines.len() {
            lines[n - 1] = text.to_string();
            fs::write(FILE_PATH, lines.join("\n") + "\n").expect("Failed Write file"); 
            println!("Line {} updated", n);

        } else {
            println!("Invalid line number");
        }
    }
}

fn delete_line(n: usize) {
    let file = OpenOptions::new()
        .read(true)
        .open(FILE_PATH);

    if let Ok(file) = file {
        let mut lines: Vec<String> = BufReader::new(file)
            .lines()
            .map(|l| l.unwrap())
            .collect();

        if n > 0 && n <= lines.len() {
            lines.remove(n - 1);
            fs::write(FILE_PATH, lines.join("\n") + "\n").expect("Failed write on file");
            println!("Line {} deleted", n);
        }
    }    else {
        println!("Invalid line number");
    }
} 