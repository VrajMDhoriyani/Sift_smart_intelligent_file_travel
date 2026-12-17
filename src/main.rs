
use std::env;
use std::fs;
use chrono::{DateTime, Local};
 // these are the similar to libraries in python 
// env helps in command line arguments. 
// fs helps in file sysytem management. 
// chrono helps in date time conversion and all. 

fn main() { // this is the main function line. 
    // rust compiler starts reading from here. 


    // Collect command-line arguments
    let args: Vec<String> = env::args().collect();
    // .collect() is a function which collects the arguments. 
    // by default first argument is the file name we are running. 
    // second one is the folder which we want to scan. 


    // Check whether the user provided a folder path
    if args.len() < 2 {
        println!("Please provide a folder path.");
        return; 
    }


    // Get the folder path. 
    let folder_path = &args[1];
    // using the normal let syntax to allocate folder path.
    // since it is not required to be changed at any point of time
    // created an immutable variable by default. 


    // Read the directory; handle errors if the folder cannot be opened
    let entries = match fs::read_dir(folder_path) { // here in the fs scope we have used the function
        // read directories which reads the directories in the folder path. 

        Ok(entries) => entries,
        Err(error) => {
            println!("Error reading folder: {}", error);
            return;
        }
    };

    println!("{:<30} {:<12} {:>12}  {}",  // this is just formatting the file information
        "FILE NAME", "EXTENSION", "SIZE (BYTES)", "MODIFIED DATE");

    println!("{}", "-".repeat(95));

    let mut total_files = 0; // this is a mutable total file counter. 

    // Process each entry in the directory
    for entry in entries {

        // Handle errors while reading individual entries
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                println!("Could not read entry: {}", error);
                continue;
            }
        };

        // Get file information
        let metadata = match entry.metadata() {
            Ok(metadata) => metadata,
            Err(error) => {
                println!("Could not read metadata: {}", error);
                continue;
            }
        };

        // Ignore folders; process only files
        if !metadata.is_file() {
            continue;
        }

        // Extract the file name
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy().to_string();

        // Extract the file extension
        let extension = match entry.path().extension() {
            Some(ext) => ext.to_string_lossy().to_string(),
            None => String::from("-"),
        };

        // Get file size in bytes
        let size = metadata.len();

        // Get and format the modification date
        let modified = match metadata.modified() {
            Ok(time) => {
                let datetime: DateTime<Local> = time.into();
                datetime.format("%Y-%m-%d %H:%M:%S").to_string()
            }
            Err(_) => String::from("Unavailable"),
        };

        // Display all file details
        println!("{:<30} {:<12} {:>12}  {}",
            name, extension, size, modified);

        total_files += 1;
    }

    println!("\nTotal files found: {}", total_files);
}
