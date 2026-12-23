//! Structured types used by the Daku API

use core::marker::PhantomData;

use crate::types::{Size, Addr, Byte, Data};

/// Uniform collection of ordered elements
#[repr(C)]
pub struct List<T> {
    size: Size,
    data: Addr,
    _phantom_data: PhantomData<[T]>,
}

/// Buffer of bytes
#[repr(transparent)]
pub struct Buff(List<Byte>);

/// utf-8 formatted text
#[repr(transparent)]
pub struct Text(Buff);

/// Message queue
#[repr(C)]
pub struct MsgQ {
    ready: List<Data>,
    queue: List<Data>,
}
