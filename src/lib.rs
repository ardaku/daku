//! Rust crate to interface with the [Daku API](https://github.com/ardaku/daku).
//! This crate only works on wasm32 platforms supporting the daku api.
//!
//! # Concurrency model of Daku
//!
//! Daku is designed to run asynchronously with completion-based I/O.  A program
//! will queue up [`Command`](ffi::Command)s over the course of running your
//! async main to send with an [`ar()`](ffi::ar) call when all wakers have been
//! awoken and `.await` yields with `Pending`.
//!
//! Daku doesn't use the concept of threads or shared memory.  You can still
//! achieve parallelism by spawning isolated child apps over the "spawn" portal.
//! These could be to either offload work or start a plugin.  These apps can be
//! communicated to over their respective channels.
//!
//! # Special Rules
//!
//! Special handling can be taken care of by using `cargo-daku`
//!
//!  - Wasm32 memory export must be named `m`
//!  - `main()` must be exported as `a`
//!  - This crate exports the global ready list pointer `r`
//!  - Any portals used must exist as a vector in the wasm file `daku` section
//!    - This is not required if you don't use portals, and use custom commands
//!      instead
//!    - App metadata may also be put after that using the optional nucleide
//!      extension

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
