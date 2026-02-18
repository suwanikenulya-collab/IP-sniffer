#  Port Scanner CLI (Rust)

This is my **first cybersecurity project written in Rust**.

##  What this tool does
- Takes an IP address
- Tries to connect to TCP ports
- Identifies whether a port is OPEN or CLOSED

## what lessons did i cover
- timeouts and blocking I/O
- addressing and formatting in netowrking
- structs and methods
- enums and patttern matching
- error handling

##  Technologies
- Rust
- TCP networking (`std::net::TcpStream`)
- CLI arguments

## How to run
cargo run 

## what are future improvements
- Add port range support
- Add threading (speed)
- Improve error handling
