mod network;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

const NUM_THREADS: usize = 3;
const STEPS_PER_THREAD: usize = 4;

struct Scheduler {
    current_turn: usize,
}

fn main() {

    // Load the network configuration.
let config = network::endpoint::NetworkConfig::load("fizzle.toml")
    .expect("Failed to load network configuration");

// Display the configured endpoints.
println!("Network configuration: {:#?}", config);

// Build the TCP server address from the configuration.
let tcp_address = format!(
    "{}:{}",
    config.io.tcp_endpoint.address,
    config.io.tcp_endpoint.port
);

// Build the UDP server address from the configuration.
let udp_address = format!(
    "{}:{}",
    config.io.udp_endpoint.address,
    config.io.udp_endpoint.port
);

// Start the TCP server in a separate thread.
let tcp_thread = thread::spawn(move || {
    if let Err(error) = network::tcp::start_tcp_server(&tcp_address) {
        eprintln!("TCP server error: {}", error);
    }
});

// Start the UDP mock server in a separate thread.
let udp_thread = thread::spawn(move || {
    if let Err(error) = network::udp::start_udp_server(&udp_address) {
        eprintln!("UDP server error: {}", error);
    }
});

    // initialize schedueler
    //in the scheduler, thread 0 gets first turn (why?)
    let scheduler = Arc::new(( //arc allows multiple threads to share ownership of this variable; schedueler. 
        Mutex::new(Scheduler { current_turn: 0 }), //proetects the scheduler state so that two threads cant modify it
        Condvar::new(),
    ));

    let mut workers = Vec::new();

    for thread_id in 0..NUM_THREADS {
        let scheduler = Arc::clone(&scheduler);

        //start a new thread with thread::spawn (...)
        // move || defines a closure 
        let worker = thread::spawn(move || {


            for step in 1..=STEPS_PER_THREAD {
                let (lock, condition) = &*scheduler;
                let mut state = lock.lock().unwrap();

                // Wait until the scheduler selects this thread.
                while state.current_turn != thread_id {
                    state = condition.wait(state).unwrap();
                }

                // Execute one controlled unit of work.
                println!("Thread {thread_id}: step {step}");

                // Give the next thread its turn.
                state.current_turn =
                    (state.current_turn + 1) % NUM_THREADS;

                condition.notify_all();
            }
        });

        workers.push(worker);
    }

    //Wait for thread to finish. 
    for worker in workers {
        worker.join().unwrap();
    }

    println!("All threads completed.");

    // Keep the network server threads running.
tcp_thread.join().unwrap();
udp_thread.join().unwrap();
}
