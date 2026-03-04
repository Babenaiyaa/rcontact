# rcontact – Contact Book CLI

A Command Line Interface (CLI) application built with Rust to manage contacts using structured argument parsing and persistent JSON storage.

---

## Features

- Add a new contact with command
- List all contacts in table format
- Search contacts (case-insensitive, partial match)
- Delete contact by ID
- Persistent storage using `contacts.json` 

---

## Tech Stack

- Rust
- Cargo
- clap (for argument parsing)
- serde / serde_json (for JSON serialization)
- prettytable-rs (for table formatting)

---

## Installation

Make sure Rust and Cargo are installed:

```bash
rustc --version
cargo --version
```

Clone the repository:

```bash
git clone https://github.com/Babenaiyaa/rcontact.git
cd rcontact
```

Build the project:

```bash
cargo build
```

---

## How to Run

Since this is a CLI tool, use:

```bash
cargo run -- <command>
```

---

## Commands

### Add Contact

Follow this given example to add new contact to the contact book.
```bash
cargo run -- add --name "John Doe" --phone "0771234567" --email "john@gmail.com"
```

- `--name` → Required
- `--phone` → Required
- `--email` → Optional

---

### List Contacts

To get all th stored contacts listed out in a table format, use
```bash
cargo run -- list
```

Example Output:

```
ID | Name      | Phone       | Email
--------------------------------------------
1  | John Doe  | 0771234567  | john@gmail.com
```

If no contacts exist:

```
No contacts found.
```

---

### Search Contact

To find contacts in the contact book with their attributes, follow this shown structure.
- Case insensitive
- Partial match supported

```bash
cargo run -- search --name "John"
```

If no match:

```
No matching contacts found.
```

---

### Delete Contact

Deleting a saved contact can be done with the command,
```bash
cargo run -- delete --id 1
```

If ID not found:

```
Contact with ID 1 not found.
```

---

## Project Structure

```
rcontact/
│── Cargo.toml
│── README.md
│── contacts.json (contacts are generated automatically here)
└── src/
    └── main.rs
```

---

Rust Assessment – Contact Book CLI