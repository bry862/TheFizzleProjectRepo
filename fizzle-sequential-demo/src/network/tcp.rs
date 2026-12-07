
use std::io::Read;
use std::net::TcpListener;

// Starts a TCP server at the specified address.
pub fn start_tcp_server(address: &str) -> std::io::Result<()> {

    // Listen for incoming TCP connections.
    let listener = TcpListener::bind(address)?;

    println!("TCP server listening on {}", address);

    // Accept incoming connections.
    for connection in listener.incoming() {
        match connection {
            Ok(mut stream) => {
                println!("New TCP connection received.");

                // Buffer used to store incoming data.
                let mut buffer = [0; 1024];

                // Read data sent by the client.
                match stream.read(&mut buffer) {
                    Ok(size) => {
                        // Convert the received bytes into readable text.
let message = String::from_utf8_lossy(&buffer[..size]);

// Display the received message.
println!("Received TCP data: {}", message);
                    }
                    Err(error) => {
                        eprintln!("Error reading TCP data: {}", error);
                    }
                }
            }

            Err(error) => {
                eprintln!("TCP connection failed: {}", error);
            }
        }
    }

    Ok(())
}
