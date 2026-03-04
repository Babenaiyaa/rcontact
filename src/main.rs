
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use prettytable::{Table, row};

const FILE_PATH: &str = "contacts.json";

#[derive(Serialize, Deserialize, Debug)]
struct Contact {
    id: u32,
    name: String,
    phone: String,
    email: Option<String>,
}

#[derive(Parser)]
#[command(name = "rcontact")]
#[command(about = "Contact Book CLI Application")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        #[arg(long)]
        name: String,
        #[arg(long)]
        phone: String,
        #[arg(long)]
        email: Option<String>,
    },
    List,
    Search {
        #[arg(long)]
        name: String,
    },
    Delete {
        #[arg(long)]
        id: u32,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { name, phone, email } => add_contact(name, phone, email),
        Commands::List => list_contacts(),
        Commands::Search { name } => search_contact(name),
        Commands::Delete { id } => delete_contact(id),
    }
}

fn load_contacts() -> Vec<Contact> {
    if !Path::new(FILE_PATH).exists() {
        return vec![];
    }

    let data = fs::read_to_string(FILE_PATH).expect("Unable to read file");
    serde_json::from_str(&data).unwrap_or_else(|_| vec![])
}

fn save_contacts(contacts: &Vec<Contact>) {
    let data = serde_json::to_string_pretty(contacts).expect("Unable to serialize");
    fs::write(FILE_PATH, data).expect("Unable to write file");
}

fn add_contact(name: String, phone: String, email: Option<String>) {
    let mut contacts = load_contacts();

    let new_id = contacts.iter().map(|c| c.id).max().unwrap_or(0) + 1;

    let new_contact = Contact {
        id: new_id,
        name,
        phone,
        email,
    };

    contacts.push(new_contact);
    save_contacts(&contacts);

    println!("Contact added");
}

fn list_contacts() {
    let contacts = load_contacts();

    if contacts.is_empty() {
        println!("No contacts found.");
        return;
    }

    let mut table = Table::new();
    table.add_row(row!["ID", "Name", "Phone", "Email"]);

    for contact in contacts {
        table.add_row(row![
            contact.id,
            contact.name,
            contact.phone,
            contact.email.unwrap_or("-".to_string())
        ]);
    }

    table.printstd();
}

fn search_contact(search_name: String) {
    let contacts = load_contacts();
    let search_lower = search_name.to_lowercase();

    let results: Vec<Contact> = contacts
        .into_iter()
        .filter(|c| c.name.to_lowercase().contains(&search_lower))
        .collect();

    if results.is_empty() {
        println!("No matching contacts found.");
        return;
    }

    let mut table = Table::new();
    table.add_row(row!["ID", "Name", "Phone", "Email"]);

    for contact in results {
        table.add_row(row![
            contact.id,
            contact.name,
            contact.phone,
            contact.email.unwrap_or("-".to_string())
        ]);
    }

    table.printstd();
}

fn delete_contact(id: u32) {
    let mut contacts = load_contacts();

    let original_len = contacts.len();
    contacts.retain(|c| c.id != id);

    if contacts.len() == original_len {
        println!("Contact with ID {} not found.", id);
        return;
    }

    save_contacts(&contacts);
    println!("Contact deleted");
}