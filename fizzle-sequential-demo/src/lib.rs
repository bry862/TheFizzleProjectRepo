use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, OnceLock};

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

type SharedScheduler = Arc<(Mutex<SchedulerState>, Condvar)>;

static SCHEDULER: OnceLock<SharedScheduler> = OnceLock::new();

fn scheduler() -> &'static SharedScheduler {
    SCHEDULER.get_or_init(|| {
        Arc::new((
            Mutex::new(SchedulerState {
                next_thread_id: 0,
                running_thread: None,
                thread_statuses: Vec::new(),
                ready_queue: VecDeque::new(),
            }),
            Condvar::new(),
        ))
    })
}

fn schedule_next_thread(scheduler: &SharedScheduler) {
    let mut state = scheduler.0.lock().unwrap();

    if state.running_thread.is_none() {
        if let Some(next_thread) = state.ready_queue.pop_front() {
            state.thread_statuses[next_thread] = ThreadStatus::Running;
            state.running_thread = Some(next_thread);
        }
    }

    scheduler.1.notify_all();
}

fn register_thread(scheduler: &SharedScheduler) -> usize {
    let mut state = scheduler.0.lock().unwrap();

    let id = state.next_thread_id;
    state.next_thread_id += 1;

    state.thread_statuses.push(ThreadStatus::Ready);
    state.ready_queue.push_back(id);

    drop(state);

    schedule_next_thread(scheduler);

    id
}

fn register_main_thread(scheduler: &SharedScheduler) -> usize {
    let mut state = scheduler.0.lock().unwrap();

    let id = state.next_thread_id;
    state.next_thread_id += 1;

    state.thread_statuses.push(ThreadStatus::Running);
    state.running_thread = Some(id);

    id
}

fn wait_for_turn(scheduler: &SharedScheduler, id: usize) {
    let mut state = scheduler.0.lock().unwrap();

    while state.running_thread != Some(id) {
        state = scheduler.1.wait(state).unwrap();
    }
}

fn yield_thread(scheduler: &SharedScheduler, id: usize) {
    let mut state = scheduler.0.lock().unwrap();

    if state.running_thread != Some(id) {
        return;
    }

    state.thread_statuses[id] = ThreadStatus::Ready;
    state.ready_queue.push_back(id);
    state.running_thread = None;

    drop(state);

    schedule_next_thread(scheduler);

    wait_for_turn(scheduler, id);
}

fn block_thread(scheduler: &SharedScheduler, id: usize) {
    let mut state = scheduler.0.lock().unwrap();

    if state.running_thread != Some(id) {
        return;
    }

    state.thread_statuses[id] = ThreadStatus::Blocked;
    state.running_thread = None;

    drop(state);

    schedule_next_thread(scheduler);
}

fn resume_thread(scheduler: &SharedScheduler, id: usize) {
    let mut state = scheduler.0.lock().unwrap();

    if state.thread_statuses[id] != ThreadStatus::Blocked {
        return;
    }

    state.thread_statuses[id] = ThreadStatus::Ready;
    state.ready_queue.push_back(id);

    drop(state);

    schedule_next_thread(scheduler);
    wait_for_turn(scheduler, id);
}

fn finish_thread(scheduler: &SharedScheduler, id: usize) {
    let mut state = scheduler.0.lock().unwrap();

    if state.running_thread != Some(id) {
        return;
    }

    state.thread_statuses[id] = ThreadStatus::Finished;
    state.running_thread = None;

    drop(state);

    schedule_next_thread(scheduler);
}

fn cancel_thread(scheduler: &SharedScheduler, id: usize) {
    let mut state = scheduler.0.lock().unwrap();

    if id >= state.thread_statuses.len() {
        return;
    }

    state.ready_queue.retain(|&queued_id| queued_id != id);

    if state.running_thread == Some(id) {
        state.running_thread = None;
    }

    state.thread_statuses[id] = ThreadStatus::Finished;

    drop(state);

    schedule_next_thread(scheduler);
}

#[unsafe(no_mangle)]
pub extern "C" fn fizzle_register_thread() -> usize {
    register_thread(scheduler())
}

#[unsafe(no_mangle)]
pub extern "C" fn fizzle_wait_for_turn(id: usize) {
    wait_for_turn(scheduler(), id);
}

#[unsafe(no_mangle)]
pub extern "C" fn fizzle_finish_thread(id: usize) {
    finish_thread(scheduler(), id);
}

#[unsafe(no_mangle)]
pub extern "C" fn fizzle_cancel_thread(id: usize) {
    cancel_thread(scheduler(), id);
}

#[unsafe(no_mangle)]
pub extern "C" fn fizzle_register_main_thread() -> usize {
    register_main_thread(scheduler())
}

#[unsafe(no_mangle)]
pub extern "C" fn fizzle_yield_thread(id: usize) {
    yield_thread(scheduler(), id);
}


#[unsafe(no_mangle)]
pub extern "C" fn fizzle_block_thread(id: usize) {
    block_thread(scheduler(), id);
}

#[unsafe(no_mangle)]
pub extern "C" fn fizzle_resume_thread(id: usize) {
    resume_thread(scheduler(), id);
}