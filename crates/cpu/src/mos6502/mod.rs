pub mod bus;
pub mod decode;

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
    /// Cycle within the current sequence, start at 1, 0 = not started.
    pub cycle: u8,
}

#[derive(Debug)]
pub struct Mos6502 {
    registers: Registers,
    phase: Phase,
    cycle: u8,
    latch: u8,
    opcode: u8,
}

impl Mos6502 {
    pub fn new() -> Self {
        Self { registers: Registers::default(), phase: Phase::Reset, cycle: 0, latch: 0, opcode: 0 }
    }

    fn reset_step<B: Mos6502Bus +?Sized>(&mut self, bus: &mut B) {
        match self.cycle {
            1..=5 => {
                let _ = bus.read(self.registers.pc);
            }
            6 => self.latch = bus.read(0xFFFC),
            7 => {
                let high = bus.read(0xFFFD);
                self.registers.pc = u16::from_le_bytes([self.latch, high]);
                self.phase = Phase::FetchOpcode;
                self.cycle = 0;
            }
            _ => unreachable!("reset is 7 cycles"),
        }
    }

    fn fetch_opcode<B: Mos6502Bus +?Sized>(&mut self, bus: &mut B) {
        self.opcode = bus.read(self.registers.pc);
        self.registers.pc = self.registers.pc.wrapping_add(1);
        self.phase = Phase::Execute;
    }
}

impl Default for Mos6502 {
    fn default() -> Self { Self::new() }
}

impl Inspect for Mos6502 {
    type Snapshot = Snapshot;

    fn snapshot(&self) -> Snapshot {
        Snapshot { registers: self.registers, phase: self.phase, cycle: self.cycle }
    }
}

impl<B: Mos6502Bus + ?Sized> Cpu<B> for Mos6502 {
    fn tick(&mut self, bus: &mut B) {
        self.cycle += 1;

        match self.phase {
            Phase::Reset => self.reset_step(bus),
            Phase::FetchOpcode => self.fetch_opcode(bus),
            Phase::FetchOperand => todo!("no test needs this yet"),
            Phase::Execute => todo!("next step"),
        }
    }
}

#[cfg(test)]
mod tests;
