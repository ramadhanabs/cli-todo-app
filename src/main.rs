use clap::{Parser, Subcommand};
use comfy_table::{Attribute, Cell, Color, ContentArrangement, Table, presets::UTF8_FULL};
use petname::petname;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, PartialOrd, Ord, Eq)]
enum Priority {
    High,
    Medium,
    Low,
}

impl Priority {
    fn from_str(s: &str) -> Result<Priority, String> {
        match s.to_lowercase().as_str() {
            "high" => Ok(Priority::High),
            "medium" => Ok(Priority::Medium),
            "low" => Ok(Priority::Low),
            _ => Err(format!("Invalid priority '{}'. Use: high, medium, low", s)),
        }
    }

    fn as_str(&self) -> &str {
        match self {
            Priority::High => "HIGH",
            Priority::Medium => "MEDIUM",
            Priority::Low => "LOW",
        }
    }

    fn color(&self) -> Color {
        match self {
            Priority::High => Color::Red,
            Priority::Medium => Color::Yellow,
            Priority::Low => Color::Green,
        }
    }
}

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "A CLI todo app", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Add {
        text: Vec<String>,

        // Priority level: high, medium, low
        #[arg(short, long)]
        priority: Option<String>,

        // Custom tag (auto-generated if not provided)
        #[arg(short, long)]
        tag: Option<String>,
    },
    List {
        #[arg(short, long)]
        priority: Option<String>,

        #[arg(short, long)]
        completed: bool,

        #[arg(short, long)]
        incomplete: bool,
    },
    Complete {
        id: usize,
    },
    Remove {
        id: usize,
    },
}

fn generate_tag() -> Result<String, String> {
    petname(2, "-").ok_or_else(|| "Failed to generated random tag".to_string())
}

#[derive(Serialize, Deserialize)]
struct Todo {
    id: usize,
    text: String,
    completed: bool,
    #[serde(default = "default_priority")]
    priority: Priority,
    #[serde(default)]
    tag: String,
}

fn default_priority() -> Priority {
    Priority::Medium
}

fn load_todos() -> Result<Vec<Todo>, String> {
    match std::fs::read_to_string("todos.json") {
        Ok(contents) => {
            let mut todos: Vec<Todo> = serde_json::from_str(&contents)
                .map_err(|x| format!("Failed to Deserialize JSON: {}", x))?;

            let needs_migration = todos.iter().any(|t| t.tag.is_empty());

            if needs_migration {
                println!("--- Migrating ---");

                for todo in &mut todos {
                    if todo.tag.is_empty() {
                        let tag = generate_tag()?;
                        todo.tag = tag;
                    }
                }

                save_todos(&todos)?;
                println!("--- Migration completed ---")
            }

            Ok(todos)
        }
        Err(_) => Ok(Vec::new()),
    }
}

fn save_todos(todos: &Vec<Todo>) -> Result<(), String> {
    let json =
        serde_json::to_string_pretty(todos).map_err(|e| format!("Serialization error: {}", e))?;

    std::fs::write("todos.json", json).map_err(|e| format!("File write error: {}", e))?;

    Ok(())
}

fn process_add(value: &str, priority: Option<Priority>, tag: Option<String>) -> Result<(), String> {
    let mut todos = load_todos()?;

    let final_tag = match tag {
        Some(t) => t,
        None => generate_tag()?,
    };

    let new_id = todos.len() + 1;
    todos.push(Todo {
        id: new_id,
        text: value.to_string(),
        completed: false,
        priority: priority.unwrap_or(Priority::Medium),
        tag: final_tag,
    });

    save_todos(&todos)?;

    Ok(())
}

fn process_list(
    filter_priority: Option<Priority>,
    filter_completed: bool,
    filter_incomplete: bool,
) -> Result<(), String> {
    let mut todos = load_todos()?;

    if let Some(priority) = filter_priority {
        todos.retain(|todo| todo.priority == priority);
    }

    match (filter_completed, filter_incomplete) {
        (true, false) => todos.retain(|todo| todo.completed),
        (false, true) => todos.retain(|todo| !todo.completed),
        _ => {}
    }

    if todos.is_empty() {
        println!("No todos yet!");
        return Ok(());
    }

    todos.sort_by_key(|todo| (todo.priority, todo.completed, todo.id));

    let mut table = Table::new();

    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("ID").add_attribute(Attribute::Bold),
            Cell::new("Status").add_attribute(Attribute::Bold),
            Cell::new("Priority").add_attribute(Attribute::Bold),
            Cell::new("Task").add_attribute(Attribute::Bold),
            Cell::new("Tag").add_attribute(Attribute::Bold),
        ]);

    for todo in todos {
        let status = if todo.completed { "[v]" } else { "[ ]" };
        table.add_row(vec![
            Cell::new(todo.id),
            Cell::new(status),
            Cell::new(todo.priority.as_str())
                .fg(todo.priority.color())
                .add_attribute(Attribute::Bold),
            Cell::new(&todo.text),
            Cell::new(todo.tag),
        ]);
    }

    println!("{table}");
    Ok(())
}

fn process_complete(id: &usize) -> Result<(), String> {
    let mut todos = load_todos()?;
    let todo = todos
        .iter_mut()
        .find(|todo| todo.id == *id)
        .ok_or(format!("Todo with id {} not found", id))?;

    todo.completed = true;

    save_todos(&todos)?;

    Ok(())
}

fn process_remove(id: &usize) -> Result<(), String> {
    let mut todos = load_todos()?;

    let index = todos
        .iter()
        .position(|todo| todo.id == *id)
        .ok_or(format!("Todo with id {} not found", id))?;

    todos.remove(index);

    save_todos(&todos)?;
    Ok(())
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Command::Add {
            text,
            priority,
            tag,
        } => {
            let todo_text = text.join(" ");
            let parsed_priority = priority
                .map(|p| Priority::from_str(&p))
                .transpose() // convert Option<Result> to Result<Option>
                .unwrap_or(None);

            process_add(&todo_text, parsed_priority, tag)
        }
        Command::List {
            priority,
            completed,
            incomplete,
        } => {
            let parsed_priority = priority
                .map(|p| Priority::from_str(&p))
                .transpose() // convert Option<Result> to Result<Option>
                .unwrap_or(None);

            process_list(parsed_priority, completed, incomplete)
        }
        Command::Complete { id } => process_complete(&id),
        Command::Remove { id } => process_remove(&id),
    };
    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
