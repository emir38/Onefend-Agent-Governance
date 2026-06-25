// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Emir Ataide

#![no_std]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AcEvent {
    pub pid: u32,
    pub ppid: u32,
    pub cmd_len: u32,
    pub command: [u8; 256],
}

#[cfg(feature = "user")]
unsafe impl aya::Pod for AcEvent {}
