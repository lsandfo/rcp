use rcp::listener;
use rcp::sender;
use std::fs;

use std::env;
use std::process::exit;

// main reads the given arguments. If the first arg doesn't start with a '-', rcp starts in Listener Mode and waits for a connection.
// It writes the received data in a file, named by whatever is in args[1].
// If you give rcp as args an IP or FQDN as first arg and a file name as second, it will try to send the file to that host.
// You can call the help with the "-h" flag.
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        let listener = listener::Server::new();
        match listener {
            Ok(mut server) => {
                println!("Wait for connection...");
                server.listen().expect("Error while receiving data!");
                println!("Data received!\nCheck integrity");
                if !server.check_sha() {
                    println!("Checksum does not match the received one!");
                    exit(1);
                }
                println!("Checksum matches!");
                server.save().expect("Data can't be saved to file!");
                println!("Data saved to file successfully");
            }
            Err(srv_err) => {
                println!("Can't start listener!\n{srv_err}");
                exit(1);
            }
        }
    } else if args.len() == 2 && args[1] == "-h" {
        println!("Send Mode: IP/FQDN Filepath\nFilename: Listener Mode");
        exit(1);
    } else if args.len() == 2 && args[1] == "-v" {
        let version: &str = env!("CARGO_PKG_VERSION");
        println!("rcp Version: {version}");
    } else if args.len() >= 3 {
        let target_ip: String = args[1].clone(); 
        let data_file: String = args[2].clone(); 
        if fs::exists(&data_file).unwrap() {
            println!("Connect to Listener...");
            let mut sender = sender::Client::new(target_ip, data_file.as_str())
                .expect("Target System not reachable!");
            println!("Send Data...");
            sender.send().unwrap();
            println!("Data sent successfully!");
        } else {
            println!("Target File '{data_file}' not found!");
            exit(1);
        }
    }
}
