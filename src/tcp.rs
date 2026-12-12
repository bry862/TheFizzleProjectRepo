use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

//Declare libc getrandom(); Fizzle can intercept this call via LD_PRELOAD
#[link(name = "c")]
unsafe extern "C"{
	fn getrandom(buf: *mut u8, buflen: usize, flags: u32) -> isize;
}
fn handle_client(mut stream: TcpStream){
	let mut buffer = [0; 1024];

	let bytes_read = stream.read(&mut buffer).expect("Failed to read from client!");
	
	let request = String::from_utf8_lossy(&buffer[..bytes_read]);
	println!("Received request: {}", request);

	let mut random_bytes = [0; 16];

	let random_count = unsafe {
		getrandom(random_bytes.as_mut_ptr(), random_bytes.len(), 0)
	};
	
	if random_count < 0 {
		eprintln!("getrandom failed");
		return;
	}

	if random_count as usize != random_bytes.len(){ 
		eprintln!("getrandom returned less than 16 bytes");
		return;
	}

	let response = format!("Received: Random bytes: {:?}", random_bytes);
	stream.write_all(response.as_bytes()).expect("Failed to write response");
}

fn main() {
	let listener = TcpListener::bind(std::net::SocketAddr::from(([127,0,0,1],8080))).expect("Failed to bind to address");
	println!("Server listening on 127.0.0.1");
	
	let (stream, _) = listener.accept().expect("Failed to accept connection");
	
	handle_client(stream);	
}
