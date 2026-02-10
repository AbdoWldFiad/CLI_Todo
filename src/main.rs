use std::collections::HashMap;
use std::str::FromStr;
use std::io::Read;

const GREEN: &str = "\x1b[92m";
const RED: &str = "\x1b[91m";
const RESET: &str = "\x1b[0m";

fn main() {
    let action = std::env::args().nth(1).expect("Please specify an action");

    let mut todo = Todo::new().expect("Initialisation of db failed");

    if action == "add" {
        let item = std::env::args().nth(2).expect("Please specify an item");
        todo.insert(item);
        match todo.save() {
            Ok(_) => println!("todo saved"),
            Err(why) => println!("An error occurred: {}", why),
        }

    } else if action == "complete" {
        let item = std::env::args().nth(2).expect("Please specify an item");
        match todo.complete(&item) {
            None => println!("'{}' is not present in the list", item),
            Some(_) => match todo.save() {
                Ok(_) => println!("todo saved"),
                Err(why) => println!("An error occurred: {}", why),
            },
        }

    } else if action == "list" {
        todo.print_progress();
        println!();
        todo.print_table();
    }
}

struct Todo {
    // use rust built in HashMap to store key - val pairs
    map: HashMap<String, bool>,
}
impl Todo {
fn new() -> Result<Todo, std::io::Error> {
    // open the db file
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .read(true)
        .open("db.txt")?;
    // read its content into a new string   
    let mut content = String::new();
    f.read_to_string(&mut content)?;

    // allocate an empty HashMap
    let mut map = HashMap::new();

    // loop over each lines of the file
    for entries in content.lines() {
        // split and bind values
        let mut values = entries.split('\t');
        let key = values.next().expect("No Key");
        let val = values.next().expect("No Value");
        // insert them into HashMap
        map.insert(String::from(key), bool::from_str(val).unwrap());
    }
    // Return Ok
    Ok(Todo { map })
}
    fn insert(&mut self, key: String) {
        // insert a new item into our map.
        self.map.insert(key, true);
     }
    fn save(self) -> Result<(), std::io::Error> {
    let mut content = String::new();
    for (k, v) in self.map {
        let record = format!("{}\t{}\n", k, v);
        content.push_str(&record)
    }
    std::fs::write("db.txt", content)
}
    fn complete(&mut self, key: &String) -> Option<()> {
        match self.map.get_mut(key) {
            Some(v) => Some(*v = false),
            None => None,  // DONT change None to none as suggested
        }
    }
    fn print_table(&self) {
    println!(
        "{:<4} | {:<30} | {:<12}",
        "#", "Task name", "In progress?"
    );
    println!("{}", "-".repeat(55));

    for (i, (task, status)) in self.map.iter().enumerate() {
        let status_str = if *status {
            format!("{}true{}", GREEN, RESET)
        } else {
            format!("{}false{}", RED, RESET)
        };

        println!(
            "{:<4} | {:<30} | {:<12}",
            i + 1,
            task,
            status_str
        );
    }
}
fn print_progress(&self) {
    let total = self.map.len();

    if total == 0 {
        println!("No tasks yet.");
        return;
    }

    let completed = self.map.values().filter(|v| !**v).count();
    let percent = completed as f32 / total as f32;

    let bar_width = 40;
    let filled = (percent * bar_width as f32).round() as usize;
    let empty = bar_width - filled;

    let bar = format!(
        "[{}{}]",
        "#".repeat(filled),
        "-".repeat(empty)
    );

    println!(
        "Progress: {} {:.1}% ({}/{})",
        bar,
        percent * 100.0,
        completed,
        total
    );
}
   
}