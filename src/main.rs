// A Contact Manager CLI to store and manage contacts.
// we implement basic CRUD operations : add, list, update, and delete contacts - all stored in memory using a 'Vec<Contact>'




use std::io::{self, Read, Write};

#[derive(Debug)]
struct Contact {
    id: usize,
    name: String,
    phone: String,
    email: String,
}


fn main() {
    let mut contacts: Vec<Contact> = Vec::new();
    let mut next_id = 1;


    loop {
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

                contacts.push(
                    Contact {
                        id: next_id,
                        name,
                        phone,
                        email
                    }
                );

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

                let len_before = contacts.len();

                contacts.retain(|c| c.id != id);

                if contacts.len() < len_before  {
                    println!("Contact deleted successfully");
                } else {
                     println!("Contact not found");
                }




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
