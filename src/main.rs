use std::collections::HashMap;
use std::io::Read;
use std::str::FromStr;

const GREEN: &str = "\x1b[92m";
const RED: &str = "\x1b[91m";
const CYAN: &str = "\x1b[96m";
const RESET: &str = "\x1b[0m";
const YELLOW: &str = "\x1b[93m";

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 || args[1] == "-h" || args[1] == "--help" {
        print_help();
        return;
    }
    let action = &args[1];
    let mut todo = Todo::new().expect("Failed to initialize database");

    match action.as_str() {
        "add" | "-a" => {
            if args.len() < 3 {
                eprintln!("Missing task name");
                return;
            }
            todo.insert(args[2].clone());
            todo.save().expect("Save failed");
            println!("Task added");
        }
        "complete" | "-c" => {
            if args.len() < 3 {
                eprintln!("Missing task identifier");
                return;
            }
            let input = &args[2];
            let result = if let Ok(index) = input.parse::<usize>() {
                todo.complete_by_index(index)
            } else {
                todo.complete_by_name(input)
            };
            match result {
                Some(_) => {
                    todo.save().expect("Save failed");
                    println!("Task completed");
                }
                None => println!("Task not found"),
            }
        }
        "list" | "-l" => {
            todo.print_progress();
            println!();
            todo.print_table();
        }
        _ => {
            println!("Unknown command: {}", action);
            print_help();
        }
    }
}

fn print_help() {
    println!();
    println!("{YELLOW}USAGE:{RESET}");
    println!("  todo [command] [arguments]");
    println!();
    println!("{YELLOW}COMMANDS:{RESET}");
    println!("  {GREEN}-a{RESET}, add <task>        ➜ Add a new task");
    println!("  {GREEN}-c{RESET}, complete <id>    ➜ Complete a task (by number or name)");
    println!("  {GREEN}-l{RESET}, list              ➜ Show all tasks");
    println!("  {GREEN}-h{RESET}, --help            ➜ Show this help message");
    println!();
    println!("{YELLOW}EXAMPLES:{RESET}");
    println!("  todo -a \"learn rust\"");
    println!("  todo -c 2");
    println!("  todo -l");
    println!();
}



struct Todo { // use rust built in HashMap to store key
    map: HashMap<String, bool>,
}
impl Todo {
    fn new() -> Result<Todo, std::io::Error> {
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open("db.txt")?;

        let mut content = String::new();
        file.read_to_string(&mut content)?;

        let mut map = HashMap::new();

        for line in content.lines() {
            let mut parts = line.split('\t');
            let key = parts.next().unwrap();
            let val = parts.next().unwrap();
            map.insert(key.to_string(), bool::from_str(val).unwrap());
        }
        Ok(Todo { map })
    }

    fn insert(&mut self, key: String) {
        self.map.insert(key, true);
    }

    fn save(self) -> Result<(), std::io::Error> {
        let mut content = String::new();
        for (k, v) in self.map {
            content.push_str(&format!("{}\t{}\n", k, v));
        }
        std::fs::write("db.txt", content)
    }

    fn complete_by_name(&mut self, key: &str) -> Option<()> {
        self.map.get_mut(key).map(|v| *v = false)
    }

    fn complete_by_index(&mut self, index: usize) -> Option<()> {
        let key = self.map.keys().nth(index - 1)?.clone();
        self.map.get_mut(&key).map(|v| *v = false)
    }

    fn print_progress(&self) {
        let total = self.map.len();
        if total == 0 {
            println!("No tasks yet.");
            return;
        }

        let completed = self.map.values().filter(|v| !**v).count();
        let percent = completed as f32 / total as f32;

        let width = 40;
        let filled = (percent * width as f32).round() as usize;
        let bar = format!(
            "[{}{}]",
            "#".repeat(filled),
            "-".repeat(width - filled)
        );
        println!(
            "Progress: {} {:.1}% ({}/{})",
            bar,
            percent * 100.0,
            completed,
            total
        );
    }

    fn print_table(&self) {
        println!(
            "{CYAN}{:<4} | {:<30} | {:<12}{RESET}",
            "#", "Task name", "In progress?"
        );
        println!("{}", "-".repeat(55));

        for (i, (task, status)) in self.map.iter().enumerate() {
            let status_str = if *status {
                format!("{GREEN}true{RESET}")
            } else {
                format!("{RED}false{RESET}")
            };

            println!(
                "{:<4} | {:<30} | {:<12}",
                i + 1,
                task,
                status_str
            );
        }
    }
}
