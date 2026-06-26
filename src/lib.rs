#![no_std]
#![doc = include_str!("../README.md")]

#[cfg(all(feature = "memory-default", feature = "memory-spifi"))]
compile_error!("features `memory-default` and `memory-spifi` are mutually exclusive");

#[cfg(not(any(feature = "memory-default", feature = "memory-spifi")))]
compile_error!("enable either `memory-default` or `memory-spifi`");

#[cfg(target_arch = "riscv32")]
mod asm;

#[cfg(target_arch = "riscv32")]
pub mod interrupt;

pub use mik32_runtime_macros::entry;
