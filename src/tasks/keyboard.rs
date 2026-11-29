use crate::{print, println};
use conquer_once::spin::OnceCell;
use core::pin::Pin;
use core::task::{Context, Poll};
use crossbeam_queue::ArrayQueue;
use futures_util::task::AtomicWaker;
use futures_util::{Stream, StreamExt};
use pc_keyboard::{DecodedKey, HandleControl, PS2Keyboard, ScancodeSet1, layouts};

static SCAN_CODE_QUEUE: OnceCell<ArrayQueue<u8>> = OnceCell::uninit();
static WAKER: AtomicWaker = AtomicWaker::new();

/// Adds scan code to the queue for processing.
/// This is used by the interrupt handler to process inputs asynchronously, so this method should not block or allocate.
pub(crate) fn add_scan_code(scan_code: u8) {
    if let Ok(queue) = SCAN_CODE_QUEUE.try_get() {
        if queue.push(scan_code).is_err() {
            println!("Scan code queue is full, input dropped");
        } else {
            WAKER.wake();
        }
    } else {
        println!("Scan code queue is uninitialised, input dropped");
    }
}

pub async fn handle_key_presses() {
    let mut scan_code_stream = ScanCodeStream::new();
    let mut keyboard = PS2Keyboard::new(
        ScancodeSet1::new(),
        layouts::Us104Key,
        HandleControl::Ignore,
    );

    while let Some(scan_code) = scan_code_stream.next().await {
        if let Ok(Some(key_event)) = keyboard.add_byte(scan_code)
            && let Some(key) = keyboard.process_keyevent(key_event)
        {
            match key {
                DecodedKey::Unicode(char) => print!("{}", char),
                DecodedKey::RawKey(key) => print!("{:?}", key),
            }
        }
    }
}

pub struct ScanCodeStream {
    _private: (),
}

impl ScanCodeStream {
    /// # Panics
    /// This method can panic if called more than once, as the stream is global to the kernel.
    pub fn new() -> Self {
        SCAN_CODE_QUEUE
            .try_init_once(|| ArrayQueue::new(100))
            .expect("ScanCodeStream::new should only be called once");

        Self { _private: () }
    }
}

impl Stream for ScanCodeStream {
    type Item = u8;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let queue = SCAN_CODE_QUEUE
            .try_get()
            .expect("scan code queue uninitialised");

        if let Some(scan_code) = queue.pop() {
            return Poll::Ready(Some(scan_code));
        }

        WAKER.register(cx.waker());

        match queue.pop() {
            Some(scan_code) => {
                WAKER.take();
                Poll::Ready(Some(scan_code))
            }
            None => Poll::Pending,
        }
    }
}
