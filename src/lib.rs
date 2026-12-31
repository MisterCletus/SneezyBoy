//! Incremental port of Snezziboy v0.26 (bubble2k, 2006).
//! SPDX-License-Identifier: GPL-2.0-or-later
#![cfg_attr(not(feature = "std"), no_std)]
pub mod mapper;
pub mod apu;
pub mod cpu;
pub mod opcode;
pub mod video;
#[cfg(feature = "std")]
pub mod builder;
