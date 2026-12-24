// Runtime library for AstraLang - implemented in Rust
// Simplified version that compiles

use std::collections::HashMap as StdHashMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc as StdArc, Mutex as StdMutex, RwLock as StdRwLock};

/// Box - Owned heap allocation (wrapper around std::boxed::Box)
pub type Box<T> = std::boxed::Box<T>;

/// Rc - Reference counted pointer
pub type Rc<T> = std::rc::Rc<T>;

/// Arc - Thread-safe reference count
pub type Arc<T> = StdArc<T>;

/// Mutex - Thread-safe mutual exclusion
pub type Mutex<T> = StdMutex<T>;

/// RwLock - Multiple readers, single writer
pub type RwLock<T> = StdRwLock<T>;

/// Cell - Interior mutability (for Copy types)
pub type Cell<T> = std::cell::Cell<T>;

/// RefCell - Runtime borrow checking
pub type RefCell<T> = std::cell::RefCell<T>;

/// Ref - Borrowed reference
pub type Ref<'a, T> = std::cell::Ref<'a, T>;

/// RefMut - Mutable borrowed reference
pub type RefMut<'a, T> = std::cell::RefMut<'a, T>;

/// Thread handle
pub type Thread = std::thread::JoinHandle<()>;

/// Thread ID
pub type ThreadId = std::thread::ThreadId;

/// Atomic Usize
pub type AtomicUsize = std::sync::atomic::AtomicUsize;

/// Atomic Isize
pub type AtomicIsize = std::sync::atomic::AtomicIsize;

/// Atomic Bool
pub type AtomicBool = std::sync::atomic::AtomicBool;

/// Once - One-time initialization
pub type Once<T> = std::sync::OnceLock<T>;

/// Channel sender
pub type Sender<T> = std::sync::mpsc::Sender<T>;

/// Channel receiver
pub type Receiver<T> = std::sync::mpsc::Receiver<T>;

/// Result type
pub type Result<T, E> = std::result::Result<T, E>;

/// Option type
pub type Option<T> = std::option::Option<T>;

/// Vec type
pub type Vec<T> = std::vec::Vec<T>;

/// String type
pub type String = std::string::String;

/// HashMap type
pub type HashMap<K, V> = StdHashMap<K, V>;

/// PhantomData for generic programming
pub struct PhantomData<T> {
    _marker: std::marker::PhantomData<T>,
}

impl<T> PhantomData<T> {
    pub fn new() -> Self {
        Self {
            _marker: std::marker::PhantomData,
        }
    }
}

impl<T> Default for PhantomData<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// ManuallyDrop - Prevent automatic dropping
pub struct ManuallyDrop<T: ?Sized> {
    value: T,
}

impl<T> ManuallyDrop<T> {
    pub fn new(value: T) -> Self {
        Self { value }
    }

    pub fn into_inner(self) -> T {
        self.value
    }

    pub fn take(&mut self) -> T
    where
        T: Default,
    {
        std::mem::take(&mut self.value)
    }
}

impl<T: ?Sized> Deref for ManuallyDrop<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T: ?Sized> DerefMut for ManuallyDrop<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

/// MaybeUninit - For uninitialized memory
pub type MaybeUninit<T> = std::mem::MaybeUninit<T>;

/// UnsafeCell - Interior mutability without borrow checking
pub type UnsafeCell<T> = std::cell::UnsafeCell<T>;

/// Global allocator
pub struct GlobalAllocator;

unsafe impl std::alloc::GlobalAlloc for GlobalAllocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        std::alloc::System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        std::alloc::System.dealloc(ptr, layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        std::alloc::System.realloc(ptr, layout, new_size)
    }
}

/// Print functions for FFI
#[no_mangle]
pub extern "C" fn _astrac_print_int(x: i64) {
    print!("{}", x);
}

#[no_mangle]
pub extern "C" fn _astrac_print_float(x: f64) {
    print!("{}", x);
}

#[no_mangle]
pub extern "C" fn _astrac_print_string(s: *const u8) {
    let slice = unsafe { std::slice::from_raw_parts(s, strlen(s)) };
    print!("{}", String::from_utf8_lossy(slice));
}

#[no_mangle]
pub extern "C" fn _astrac_println() {
    println!();
}

fn strlen(s: *const u8) -> usize {
    let mut len = 0;
    unsafe {
        while *s.add(len) != 0 {
            len += 1;
        }
    }
    len
}

/// Assert sizes match C expectations
const _: () = {
    assert!(std::mem::size_of::<i8>() == 1);
    assert!(std::mem::size_of::<i16>() == 2);
    assert!(std::mem::size_of::<i32>() == 4);
    assert!(std::mem::size_of::<i64>() == 8);
    assert!(std::mem::size_of::<f32>() == 4);
    assert!(std::mem::size_of::<f64>() == 8);
    assert!(std::mem::size_of::<bool>() == 1);
    assert!(std::mem::size_of::<char>() == 4);
};
