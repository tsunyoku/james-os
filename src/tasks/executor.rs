use crate::tasks::{Task, TaskId};
use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::task::Wake;
use core::task::{Context, Poll, Waker};
use crossbeam_queue::ArrayQueue;

pub struct Executor {
    // This tracks all tasks yet to be completed.
    // Being in this map does not necessarily mean that it is currently executing, or that it has been waked.
    tasks: BTreeMap<TaskId, Task>,

    // Tasks in this queue have been woken, and need to be polled.
    // When a task is first spawned, they are put in this queue immediately so that the task actually starts.
    task_queue: Arc<ArrayQueue<TaskId>>,

    waker_cache: BTreeMap<TaskId, Waker>,
}

impl Executor {
    #[must_use]
    pub fn new() -> Self {
        Self {
            tasks: BTreeMap::new(),
            task_queue: Arc::new(ArrayQueue::new(100)),
            waker_cache: BTreeMap::new(),
        }
    }

    /// # Panics
    /// This method can panic if an already-spawned task is attempted to be spawned again.
    pub fn spawn(&mut self, task: Task) {
        let task_id = task.id;

        assert!(
            self.tasks.insert(task_id, task).is_none(),
            "Task is already spawned"
        );

        self.task_queue.push(task_id).expect("Task queue full");
    }

    pub fn run(&mut self) -> ! {
        loop {
            self.poll_ready_tasks();
            self.sleep_if_idle();
        }
    }

    fn poll_ready_tasks(&mut self) {
        // This could be improved by providing the ability for a task to specify its priority
        // Meaning we would poll in order of priority rather than completely FIFO.
        while let Some(task_id) = self.task_queue.pop() {
            let Some(task) = self.tasks.get_mut(&task_id) else {
                continue;
            };

            let waker = self
                .waker_cache
                .entry(task_id)
                .or_insert_with(|| TaskWaker::new_waker(task_id, self.task_queue.clone()));

            let mut context = Context::from_waker(waker);

            match task.poll(&mut context) {
                Poll::Ready(()) => {
                    self.tasks.remove(&task_id);
                    self.waker_cache.remove(&task_id);
                }
                Poll::Pending => {}
            }
        }
    }

    fn sleep_if_idle(&self) {
        x86_64::instructions::interrupts::disable();

        if self.task_queue.is_empty() {
            x86_64::instructions::interrupts::enable_and_hlt();
        } else {
            x86_64::instructions::interrupts::enable();
        }
    }
}

struct TaskWaker {
    task_id: TaskId,
    task_queue: Arc<ArrayQueue<TaskId>>,
}

impl TaskWaker {
    fn new_waker(task_id: TaskId, task_queue: Arc<ArrayQueue<TaskId>>) -> Waker {
        Waker::from(Arc::new(Self {
            task_id,
            task_queue,
        }))
    }

    fn wake_task(&self) {
        self.task_queue.push(self.task_id).expect("Task queue full");
    }
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.wake_task();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.wake_task();
    }
}
