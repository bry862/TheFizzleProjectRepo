
#define _GNU_SOURCE
#include <stdio.h>
#include <pthread.h>
#include <dlfcn.h>
#include <stdlib.h>
#include <stddef.h>
#include <errno.h>

static __thread size_t fizzle_thread_id;
static __thread int fizzle_thread_registered = 0;

// Functions exported by the Rust scheduler
extern size_t fizzle_register_thread(void);
extern void fizzle_wait_for_turn(size_t id);
extern void fizzle_finish_thread(size_t id);
extern void fizzle_cancel_thread(size_t id);
extern size_t fizzle_register_main_thread(void);
extern void fizzle_yield_thread(size_t id);
extern void fizzle_block_thread(size_t id);
extern void fizzle_resume_thread(size_t id);

__attribute__((constructor))
static void fizzle_initialize(void) {
    
    fizzle_thread_id = fizzle_register_main_thread();
    fizzle_thread_registered = 1;
    printf("[Fizzle] Main thread registered: %zu\n", fizzle_thread_id);
}

// Function pointer to the original pthread_create()
typedef int (*pthread_create_fn)(
    pthread_t *,
    const pthread_attr_t *,
    void *(*)(void *),
    void *
);

// Function pointer to the original pthread_join()
typedef int (*pthread_join_fn)(
    pthread_t,
    void **
);

// Stores the original thread function and its argument
typedef struct {
    void *(*start_routine)(void *);
    void *arg;
    size_t thread_id;
} thread_context;

// Wrapper executed when the new thread starts
void *thread_wrapper(void *arg) {
    thread_context *context = (thread_context *)arg;

    fizzle_thread_id = context->thread_id;

    fizzle_thread_registered = 1;

    fizzle_wait_for_turn(fizzle_thread_id);

    void *result = context->start_routine(context->arg);

    fizzle_finish_thread(fizzle_thread_id);

    free(context);

    return result;
}

// Intercepts pthread_create()
int pthread_create(
    pthread_t *thread,
    const pthread_attr_t *attr,
    void *(*start_routine)(void *),
    void *arg
) {
    printf("[Fizzle] Intercepted pthread_create()\n");

    pthread_create_fn real_pthread_create =
        (pthread_create_fn)dlsym(RTLD_NEXT, "pthread_create");

    if (real_pthread_create == NULL) {
        return ENOSYS;
    }

    thread_context *context = malloc(sizeof(thread_context));

    if (context == NULL) {
        return EAGAIN;
    }

    context->start_routine = start_routine;
    context->arg = arg;

    // Register this thread with the Rust scheduler
    context->thread_id = fizzle_register_thread();

    int result = real_pthread_create(
        thread,
        attr,
        thread_wrapper,
        context
    );

    if (result != 0) {
        fizzle_cancel_thread(context->thread_id);
        free(context);
    }

    return result;
}

int pthread_join(pthread_t thread, void **retval) {
   
    if (!fizzle_thread_registered) {
        pthread_join_fn real_pthread_join =
        (pthread_join_fn)dlsym(RTLD_NEXT, "pthread_join");

        if (real_pthread_join == NULL) {
            return ENOSYS;
        }

        return real_pthread_join(thread, retval);
    }

    pthread_join_fn real_pthread_join =
        (pthread_join_fn)dlsym(RTLD_NEXT, "pthread_join");

    if (real_pthread_join == NULL) {
        return ENOSYS;
    }

    // Release this thread's scheduler slot.
    fizzle_block_thread(fizzle_thread_id);

    // Perform the actual join.
    int result = real_pthread_join(thread, retval);

    // Re-enter the scheduler and wait for permission.
    fizzle_resume_thread(fizzle_thread_id);

    return result;
}