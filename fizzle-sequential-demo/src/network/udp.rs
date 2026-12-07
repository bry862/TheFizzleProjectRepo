
use std::net::UdpSocket;

// Starts a UDP mock server at the specified address.
pub fn start_udp_server(address: &str) -> std::io::Result<()> {

    // Bind the UDP socket to the specified IP address and port.
    let socket = UdpSocket::bind(address)?;

    println!("UDP mock server listening on {}", address);

    // Buffer used to store incoming UDP messages.
    let mut buffer = [0; 1024];

    // Wait for incoming UDP messages.
    loop {
        match socket.recv_from(&mut buffer) {
            Ok((size, source)) => {
                println!("Received UDP message from {}", source);

                // Display the received message.
                // Convert the received bytes into readable text.
let message = String::from_utf8_lossy(&buffer[..size]);

// Display the received UDP message.
println!("UDP data: {}", message);

                // Send a simple response back to the client.
                let response = b"Mock service response";

                socket.send_to(response, source)?;
            }

            Err(error) => {
                eprintln!("UDP communication error: {}", error);
            }
        }
    }
}
