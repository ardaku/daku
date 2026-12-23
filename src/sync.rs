//! Single-thread synchronization primitives

use core::{
    cell::UnsafeCell,
    sync::atomic::{AtomicBool, Ordering},
};

/// Single-threaded mutex
///
/// Panics on contention (if locked while already locked, since it would be a
/// deadlock)
#[derive(Debug)]
pub struct Mutex<T>
where
    T: ?Sized,
{
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

unsafe impl<T: ?Sized + Send> Send for Mutex<T> {}

unsafe impl<T: ?Sized + Send> Sync for Mutex<T> {}

impl<T> Mutex<T> {
    /// Create a new mutex in an unlocked state ready for use.
    pub const fn new(data: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }

    /// Get a mutable pointer to the underlying data.
    ///
    /// # Safety
    ///
    ///  - Ensure that the access is unique (no active references, mutable or
    ///    not) when casting to `&mut T`
    ///  - Ensure that there are no mutations or mutable aliases going on when
    ///    casting to `&T`
    pub const fn get(&self) -> *mut T {
        self.data.get()
    }

    /// Return a mutable reference to the underlying data.
    pub const fn get_mut(&mut self) -> &mut T {
        self.data.get_mut()
    }

    /// Acquire a mutable reference to the underlying data.
    ///
    /// Similar to [`LocalKey::with_borrow_mut()`]
    ///
    /// [`LocalKey::with_borrow_mut()`]: std::thread::LocalKey::with_borrow_mut
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        if self.locked.fetch_or(true, Ordering::Acquire) {
            contention_panic();
        }

        // SAFETY: Checked for contention above, is a unique reference
        let ret = f(unsafe { &mut *self.get() });

        self.locked.store(false, Ordering::Release);
        ret
    }

    /// Consume this mutex, returning the underlying data.
    pub fn into_inner(self) -> T {
        self.data.into_inner()
    }
}

const fn contention_panic() {
    panic!("contention detected")
}
