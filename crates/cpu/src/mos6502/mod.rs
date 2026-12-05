pub mod bus;

pub use bus::{Lines, Mos6502Bus};

use crate::{Cpu, Inspect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase { Reset, FetchOpcode, FetchOperand, Execute }

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Registers {
    pub pc: u16,
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub s: u8,
    pub p: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Snapshot {
    pub registers: Registers,
    pub phase: Phase,
    /// Cycle within the current sequence, startat at 1, 0 = not started.
    pub cycle: u8,
}

#[derive(Debug)]
pub struct Mos6502 {
    registers: Registers,
    phase: Phase,
    cycle: u8,
    latch: u8,
}

impl Mos6502 {
    pub fn new() -> Self {
        Self { registers: Registers::default(), phase: Phase::Reset, cycle: 0, latch: 0 }
    }
}

impl Default for Mos6502 {
    fn default() -> Self { Self::new() }
}

impl Inspect for Mos6502 {
    type Snapshot = Snapshot;

    fn snapshot(&mut self) -> Snapshot {
        Snapshot { registers: self.registers, phase: self.phase, cycle: self.cycle }
    }
}

impl<B: Mos6502Bus + ?Sized> Cpu<B> for Mos6502 {
    fn tick(&mut self, bus: &mut B) {
        self.cycle += 1;

        match self.cycle {
            1..=5 => {
                // Internal reset cycles: still one bus access each.
                // The value is ignored for now.
                let _ = bus.read(self.registers.pc);
            }
            6 => self.latch = bus.read(0xFFFC),
            7 => {
                let high = bus.read(0xFFFD);
                self.registers.pc = u16::from_le_bytes([self.latch, high]);
                self.phase = Phase::FetchOpcode;
            },
            _ => todo!("next test"),
        }
    }
}

#[cfg(test)]
mod tests;
