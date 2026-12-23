//! Rust crate to interface with the [Daku API].  This crate only works on
//! WebAssembly platforms supporting the daku api.
//!
//! [Daku API]: https://ardaku.org/daku/

#![no_std]
#![doc(
    html_logo_url = "https://ardaku.github.io/mm/logo.svg",
    html_favicon_url = "https://ardaku.github.io/mm/icon.svg",
    html_root_url = "https://docs.rs/daku"
)]
#![warn(
    anonymous_parameters,
    missing_copy_implementations,
    missing_debug_implementations,
    missing_docs,
    nonstandard_style,
    rust_2018_idioms,
    single_use_lifetimes,
    trivial_casts,
    trivial_numeric_casts,
    unreachable_pub,
    unused_extern_crates,
    unused_qualifications,
    variant_size_differences
)]

// FIXME Don't require target os
#[cfg(not(all(
    daku,
    target_arch = "wasm32",
    target_endian = "little",
    target_env = "",
    target_family = "wasm",
    target_os = "unknown",
    target_pointer_width = "32",
    target_vendor = "unknown",
)))]
compile_error!("Target is not wasm32-daku");

extern crate alloc;

// New
pub mod types;
pub mod structs;

pub mod ffi;

pub mod api;
pub mod cmd;
pub mod run;
pub mod sync;
pub mod sys;
pub mod tls;

mod global;
mod portal;
mod sealed;

// FIXME: Remove
// pub mod cpu_info;
