#![no_std]

mod mutex;

use core::marker::PhantomData;

pub use self::mutex::Mutex;

#[derive(Clone, Copy, Debug)]
pub struct CriticalSection<'cs> {
    _private: PhantomData<&'cs ()>,
    _not_send_sync: PhantomData<*mut ()>,
}

impl<'cs> CriticalSection<'cs> {
    pub fn new() -> Self {
        Self {
            _private: PhantomData,
            _not_send_sync: PhantomData,
        }
    }
}

#[inline]
pub fn with<R>(f: impl FnOnce(CriticalSection) -> R) -> R {
    f(CriticalSection::new())
}
