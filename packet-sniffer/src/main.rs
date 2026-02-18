use std::env;
use std::net::TcpStream; // Import TcpStream for checking open ports
use std::time::Duration; // Import Duration for setting a timeout on the connection attempt

fn main() {
    let args: Vec<String> = env::args().collect(); // Collect command-line arguments into a vector

    if args.len() < 2 {
        eprintln!("Usage: cargo run -- <IP_ADDRESS>");// Check if the user provided an IP address as an argument
        return;
    }

    let ip = &args[1]; // Get the IP address from the command-line arguments

    for port in 1..=1024 {
        let address = format!("{}:{}", ip, port); // Create a string in the format "IP:PORT" for the connection attempt

        if TcpStream::connect_timeout(
            &address.parse().unwrap(), // Attempt to connect to the specified address with a timeout
            Duration::from_millis(500), // Set a timeout of 500 milliseconds for the connection attempt
        ).is_ok() {
            println!("Port {} is OPEN", port); // If the connection is successful, print that the port is open
        }
    }
}
