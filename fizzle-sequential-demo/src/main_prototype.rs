use std::thread;
use std::sync::{Arc, Mutex, Condvar};
use std::collections::VecDeque;

#[derive(Clone, PartialEq)]
enum ThreadStatus {
    Ready,
    Running,
    Blocked,
    Finished,
}

struct SchedulerState {
    next_thread_id: usize,
    running_thread: Option<usize>,
    thread_statuses: Vec<ThreadStatus>,
    ready_queue: VecDeque<usize>,
}

fn schedule_next_thread(
    scheduler: &Arc<(Mutex<SchedulerState>, Condvar)>
) {
    let mut state = scheduler.0.lock().unwrap();

    if state.running_thread.is_none() {
        if let Some(next_thread) = state.ready_queue.pop_front() {
            state.thread_statuses[next_thread] = ThreadStatus::Running;
            state.running_thread = Some(next_thread);
        }
    }

    scheduler.1.notify_all();
}

fn register_thread(scheduler: &Arc<(Mutex<SchedulerState>, Condvar)>) -> usize {
    let mut state = scheduler.0.lock().unwrap();
    let id = state.next_thread_id;
    state.next_thread_id += 1;
    state.thread_statuses.push(ThreadStatus::Ready);
    state.ready_queue.push_back(id);

    drop(state);
    schedule_next_thread(scheduler);




    scheduler.1.notify_all();

    id
}


fn block_thread(
    scheduler: &Arc<(Mutex<SchedulerState>, Condvar)>,
    id: usize,
) {
    //first, stop current thread by making it 'Blocked' and running thread = none
    let mut state = scheduler.0.lock().unwrap();

    if let Some(status) = state.thread_statuses.get(id) {
        if *status != ThreadStatus::Running {
            return;
        }
    } else {
        return;
    }

    state.thread_statuses[id] = ThreadStatus::Blocked;
    state.running_thread = None;

    //Choose next thread
    drop(state);
    schedule_next_thread(scheduler);

    let mut state = scheduler.0.lock().unwrap();

    while state.running_thread != Some(id) {
        state = scheduler.1.wait(state).unwrap();
    }
}

fn unblock_thread(
    scheduler: &Arc<(Mutex<SchedulerState>, Condvar)>,
    id: usize,
) {


    let mut state = scheduler.0.lock().unwrap();

    if let Some(status) = state.thread_statuses.get(id) {
        if *status != ThreadStatus::Blocked {
            return;
        }
    } else {
        return;
    }   

    state.thread_statuses[id] = ThreadStatus::Ready;
    state.ready_queue.push_back(id);

    drop(state);
    schedule_next_thread(scheduler);
}



fn spawn_registered_thread(
    scheduler: Arc<(Mutex<SchedulerState>, Condvar)>
) -> thread::JoinHandle<()> {
    let id = register_thread(&scheduler);

    let thread_scheduler = Arc::clone(&scheduler);

    let handle = thread::spawn(move || {

        let mut state = thread_scheduler.0.lock().unwrap();

        // Wait until this thread is selected.
        while state.running_thread != Some(id) {
            state = thread_scheduler.1.wait(state).unwrap();
        }

        drop(state);

        //Work
        println!("Thread {} executed", id);
        thread::sleep(std::time::Duration::from_secs(2));

        //simulate thread 0 getting blocked
        if id == 0 {
            println!("Thread 0 is blocking...");
            block_thread(&thread_scheduler, id);
            println!("Thread 0 resumed!");
        }

        let mut state = thread_scheduler.0.lock().unwrap();


        // Mark this thread as finished.
        state.thread_statuses[id] = ThreadStatus::Finished;
        state.running_thread = None;

        drop(state);
        schedule_next_thread(&thread_scheduler);
    });

    handle
    
}

fn main() {

    

    // Shared scheduler.
    let scheduler = Arc::new((
        Mutex::new(SchedulerState {
            next_thread_id: 0,
            running_thread: None,
            thread_statuses: Vec::new(),
            ready_queue: VecDeque::new(),
        }),
        Condvar::new(),
    ));

    let mut threads = Vec::new();

    // Register the first thread.
    threads.push(spawn_registered_thread(Arc::clone(&scheduler)));

    // Simulate a later thread arrival.
    thread::sleep(std::time::Duration::from_secs(1));

    // Register another thread.
    threads.push(spawn_registered_thread(Arc::clone(&scheduler)));

    // Simulate I/O completion for thread 0.
    let io_scheduler = Arc::clone(&scheduler);

    let io_handle = thread::spawn(move || {
        thread::sleep(std::time::Duration::from_secs(3));

        println!("I/O completed for thread 0");
        unblock_thread(&io_scheduler, 0);
    });

    // Wait for all threads to finish.
    for handle in threads {
        handle.join().unwrap();
    }
    io_handle.join().unwrap();

    
}
