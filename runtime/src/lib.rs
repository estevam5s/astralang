// Runtime library for AstraLang - implemented in Rust

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Global allocator wrapper
pub struct AstraAllocator;

unsafe impl GlobalAlloc for AstraAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        System.alloc(layout)
    }
    
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
    
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        System.realloc(ptr, layout, new_size)
    }
}

/// Box - Owned heap allocation
pub struct Box<T: ?Sized> {
    ptr: *mut T,
}

impl<T> Box<T> {
    pub fn new(value: T) -> Self {
        let ptr = std::alloc::alloc(Layout::new::<T>()) as *mut T;
        unsafe { ptr.write(value); }
        Self { ptr }
    }
    
    pub fn into_raw(b: Box<T>) -> *mut T {
        let ptr = b.ptr;
        std::mem::forget(b);
        ptr
    }
    
    pub unsafe fn from_raw(ptr: *mut T) -> Self {
        Self { ptr }
    }
}

impl<T: ?Sized> Box<T> {
    pub fn as_ref(&self) -> &T {
        unsafe { &*self.ptr }
    }
    
    pub fn as_mut(&mut self) -> &mut T {
        unsafe { &mut *self.ptr }
    }
}

impl<T: ?Sized> Drop for Box<T> {
    fn drop(&mut self) {
        unsafe {
            std::ptr::drop_in_place(self.ptr);
            std::alloc::dealloc(self.ptr as *mut u8, Layout::new::<T>());
        }
    }
}

/// Rc - Reference counted pointer
pub struct Rc<T> {
    ptr: *mut RcBox<T>,
}

struct RcBox<T> {
    value: T,
    ref_count: AtomicUsize,
}

impl<T> Rc<T> {
    pub fn new(value: T) -> Self {
        let box = Box::new(RcBox {
            value,
            ref_count: AtomicUsize::new(1),
        });
        Self { ptr: Box::into_raw(box) }
    }
    
    pub fn clone(&self) -> Self {
        unsafe {
            (*self.ptr).ref_count.fetch_add(1, Ordering::Relaxed);
        }
        Self { ptr: self.ptr }
    }
    
    pub fn get_ref(&self) -> &T {
        unsafe { &(*self.ptr).value }
    }
}

impl<T> Drop for Rc<T> {
    fn drop(&mut self) {
        unsafe {
            let count = (*self.ptr).ref_count.fetch_sub(1, Ordering::Release);
            if count == 1 {
                std::sync::atomic::fence(Ordering::Acquire);
                let box = Box::from_raw(self.ptr);
                drop(box);
            }
        }
    }
}

/// Arc - Thread-safe reference count
pub struct Arc<T> {
    ptr: *mut ArcBox<T>,
}

struct ArcBox<T> {
    value: T,
    ref_count: AtomicUsize,
}

unsafe impl<T: Send + Sync> Send for Arc<T> {}
unsafe impl<T: Send + Sync> Sync for Arc<T> {}

impl<T> Arc<T> {
    pub fn new(value: T) -> Self {
        let box = Box::new(ArcBox {
            value,
            ref_count: AtomicUsize::new(1),
        });
        Self { ptr: Box::into_raw(box) }
    }
    
    pub fn clone(&self) -> Self {
        unsafe {
            (*self.ptr).ref_count.fetch_add(1, Ordering::Relaxed);
        }
        Self { ptr: self.ptr }
    }
    
    pub fn get_ref(&self) -> &T {
        unsafe { &(*self.ptr).value }
    }
}

impl<T> Drop for Arc<T> {
    fn drop(&mut self) {
        unsafe {
            let count = (*self.ptr).ref_count.fetch_sub(1, Ordering::Release);
            if count == 1 {
                std::sync::atomic::fence(Ordering::Acquire);
                let box = Box::from_raw(self.ptr);
                drop(box);
            }
        }
    }
}

/// Cell - Interior mutability
pub struct Cell<T> {
    value: T,
}

impl<T> Cell<T> {
    pub fn new(value: T) -> Self {
        Self { value }
    }
    
    pub fn get(&self) -> T where T: Copy {
        self.value
    }
    
    pub fn set(&mut self, value: T) {
        self.value = value;
    }
    
    pub fn take(&mut self) -> T where T: Default {
        std::mem::take(&mut self.value)
    }
    
    pub fn replace(&mut self, value: T) -> T {
        std::mem::replace(&mut self.value, value)
    }
}

/// RefCell - Borrow checking at runtime
pub struct RefCell<T> {
    value: T,
    borrow_count: Cell<isize>,
}

impl<T> RefCell<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            borrow_count: Cell::new(0),
        }
    }
    
    pub fn borrow(&self) -> Ref<T> {
        let count = self.borrow_count.get();
        self.borrow_count.set(count + 1);
        Ref { cell: self }
    }
    
    pub fn borrow_mut(&mut self) -> RefMut<T> {
        let count = self.borrow_count.get();
        self.borrow_count.set(count + 1);
        RefMut { cell: self }
    }
    
    pub fn try_borrow(&self) -> Option<Ref<T>> {
        if self.borrow_count.get() >= 0 {
            Some(self.borrow())
        } else {
            None
        }
    }
    
    pub fn try_borrow_mut(&mut self) -> Option<RefMut<T>> {
        if self.borrow_count.get() == 0 {
            Some(self.borrow_mut())
        } else {
            None
        }
    }
}

pub struct Ref<'a, T> {
    cell: &'a RefCell<T>,
}

impl<T> Drop for Ref<'_, T> {
    fn drop(&mut self) {
        let count = self.cell.borrow_count.get();
        self.cell.borrow_count.set(count - 1);
    }
}

impl<T> Deref for Ref<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.cell.value
    }
}

pub struct RefMut<'a, T> {
    cell: &'a mut RefCell<T>,
}

impl<T> Drop for RefMut<'_, T> {
    fn drop(&mut self) {
        let count = self.cell.borrow_count.get();
        self.cell.borrow_count.set(count - 1);
    }
}

impl<T> DereFMut for RefMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.cell.value
    }
}

use std::ops::{Deref, DerefMut};

/// Mutex - Thread-safe mutual exclusion
pub struct Mutex<T> {
    data: T,
    locked: Cell<bool>,
}

impl<T> Mutex<T> {
    pub fn new(data: T) -> Self {
        Self { data, locked: Cell::new(false) }
    }
    
    pub fn lock(&self) -> MutexGuard<T> {
        while self.locked.get() {
            // Spin wait
            std::thread::yield_now();
        }
        self.locked.set(true);
        MutexGuard { mutex: self }
    }
    
    pub fn try_lock(&self) -> Option<MutexGuard<T>> {
        if self.locked.get() {
            None
        } else {
            self.locked.set(true);
            Some(MutexGuard { mutex: self })
        }
    }
}

pub struct MutexGuard<'a, T> {
    mutex: &'a Mutex<T>,
}

impl<T> Drop for MutexGuard<'_, T> {
    fn drop(&mut self) {
        self.mutex.locked.set(false);
    }
}

impl<T> Deref for MutexGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.mutex.data
    }
}

impl<T> DerefMut for MutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.mutex.data
    }
}

/// Once - One-time initialization
pub struct Once<T> {
    cell: Cell<Option<T>>,
}

impl<T> Once<T> {
    pub fn new() -> Self {
        Self { cell: Cell::new(None) }
    }
    
    pub fn call_once<F: FnOnce() -> T>(&self, f: F) -> &T {
        if self.cell.get().is_none() {
            self.cell.set(Some(f()));
        }
        self.cell.get().as_ref().unwrap()
    }
}

impl<T> Default for Once<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Thread-local storage
pub struct ThreadLocal<T: Send + Sync> {
    cell: Cell<Option<T>>,
}

impl<T: Send + Sync> ThreadLocal<T> {
    pub fn new() -> Self {
        Self { cell: Cell::new(None) }
    }
    
    pub fn get(&self) -> Option<&T> {
        self.cell.get().as_ref()
    }
    
    pub fn set(&self, value: T) {
        self.cell.set(Some(value));
    }
}

/// Panic handler
#[panic_handler]
fn panic_handler(info: &std::panic::PanicInfo) {
    let message = if let Some(s) = info.payload().downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = info.payload().downcast_ref::<String>() {
        s.clone()
    } else {
        "Unknown panic".to_string()
    };
    
    let location = info.location()
        .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
        .unwrap_or_else(|| "unknown".to_string());
    
    eprintln!("PANIC at {}: {}", location, message);
}

/// Entry point for AstraLang programs
#[no_mangle]
pub extern "C" fn _astrac_start() -> i64 {
    // This would call main()
    0
}

/// Print functions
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

fn strlen(s: *const u8) -> usize {
    let mut len = 0;
    unsafe {
        while *s.add(len) != 0 {
            len += 1;
        }
    }
    len
}

/// Memory allocation
#[no_malloc]
#[alloc_error_handler]
fn alloc_error(layout: std::alloc::Layout) -> ! {
    panic!("Allocation failed: {:?}", layout);
}
