// A Contact Manager CLI to store and manage contacts.
// we implement basic CRUD operations : add, list, update, and delete contacts - all stored in memory using a 'Vec<Contact>'




use std::io::{self, Read, Write, BufReader, BufRead};
use std::fs::{self, File, OpenOptions};

#[derive(Debug, Clone)]
struct Contact {
    id: usize,
    name: String,
    phone: String,
    email: String,
}

const FILE_PATH: &str = "contacts.txt";


fn main() {
    
    
    loop {
        let mut contacts: Vec<Contact> = read_from_file();
        let mut next_id: usize = contacts.last().map(|c| c.id + 1).unwrap_or(1);
        println!("\n----------- Contact Manager:-----------");
        println!("1. Add Contact");
        println!("2. View Contacts");
        println!("3. Search Contact");
        println!("4. Delete Contact");
        println!("5. Exit");

        let choice: String = input("Enter your choice :");
        match choice.trim() {
            "1" => {
                let name: String = input("Name: ");
                let phone: String = input("Phone: ");
                let email: String = input("Email: ");

                save_to_file(Contact {
                        id: next_id,
                        name,
                        phone,
                        email
                    });

                println!("Contact added successfully with ID : {}", next_id);
                next_id += 1;

            },

            "2" => {
                if contacts.is_empty() {
                    println!("No contacts.")
                } else {
                    println!("Contact List");
                    for contact in &contacts {
                        println!("Contact with ID {}", contact.id);
                        println!("Name: {}", contact.name);
                        println!("Phone: {}", contact.phone);
                        println!("Email: {}", contact.email);
                    }
                    
                }

        
                
            },

            "3" => {
                let query = input("Search by name or email : ");
                let results: Vec<&Contact> = contacts.iter().filter(|c| c.name.contains(&query) || c.email.contains(&query)).collect();

                if results.is_empty() {
                    println!("No contact found!");
                } else {
                    println!("contacts founded");
                    for contact in results {
                        println!("Name: {}", contact.name);
                        println!("Phone: {}", contact.phone);
                        println!("Email: {}", contact.email);
                    }
                }
            },

            "4" => {
                let id = input("Enter the id of the contact :").parse::<usize>().unwrap_or(0);
                delete_contact_from_file(id)




            },

            "5" => {
                println!("Goodbye !");
                return;

        }

            _ => print!("Invalid choice, please select a number between 1 and 5!")


        }
    }
}



fn input(prompt: &str) -> String {
    
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut buf: String = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    buf.trim().to_string()

}

fn save_to_file(contact: Contact) {
    let file = OpenOptions::new()
        .read(true)
        .open(FILE_PATH);
    if let Ok(file) = file {
        let mut contacts: Vec<String> = BufReader::new(file)
            .lines()
            .map(|l| l.unwrap())
            .collect();
        let content: String = format!("{} | {} | {} | {}", 
                                        contact.id,
                                        contact.name,
                                        contact.phone,
                                        contact.email);
        if contacts.is_empty() {
            fs::write(FILE_PATH, content + "\n").expect("Failed write file");
            println!("Contact saved successfully !")
        } else {
            contacts.push(content);
            fs::write(FILE_PATH, contacts.join("\n") + "\n").expect("Failed write file");
            println!("Contact added successfully to the file !");
        }
    } else {
        println!("Invalid file");
    }
}


fn read_from_file() -> Vec<Contact> {
    let file = OpenOptions::new()
        .read(true)
        .open(FILE_PATH);

    let mut contacts = Vec::new();

    if let Ok(file) = file {
        let reader = BufReader::new(file);
        for line in reader.lines() {
            if let Ok(line) = line {
                // Expect format: id | name | phone | email
                let parts: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
                if parts.len() == 4 {
                    if let Ok(id) = parts[0].parse::<usize>() {
                        contacts.push(Contact {
                            id,
                            name: parts[1].to_string(),
                            phone: parts[2].to_string(),
                            email: parts[3].to_string(),
                        });
                    }
                }
            }
        }
    }
    contacts
}     

fn delete_contact_from_file(n: usize) {
    let contacts: Vec<Contact> = read_from_file();
    let new_contacts: Vec<Contact> = contacts.clone().into_iter().filter(|c| c.id != n).collect();
    if new_contacts.len() < contacts.len() {
        fs::write(FILE_PATH, "");
        for contact in new_contacts {
            save_to_file(contact);
        }
        println!("Contact deleted successfully !")
    } else {
        println!("Contact not found !");
    }
}