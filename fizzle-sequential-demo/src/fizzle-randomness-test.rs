//Declare libc getrandom(); Fizzle can intercept this call via LD_PRELOAD
#[link(name = "c")]
unsafe extern "C"{
        fn getrandom(buf: *mut u8, buflen: usize, flags: u32) -> isize;
}

fn main() {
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

	println!("Received: Random bytes: {:?}", random_bytes);
}
