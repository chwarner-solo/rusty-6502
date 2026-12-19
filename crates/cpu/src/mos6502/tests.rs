use super::*;
use crate::{Cpu, Inspect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Access {
    Read(u16),
    Write(u16, u8)
}

struct FakeBus {
    memory: Box<[u8; 0x1_0000]>,
    lines: Lines,
    log: Vec<Access>,
}

impl FakeBus {
    fn new() -> Self {
        Self {
            memory: Box::new([0; 0x1_0000]),
            lines: Lines::default(),
            log: Vec::new(),
        }
    }

    fn load(mut self, address: u16, bytes: &[u8]) -> Self {
        let start = usize::from(address);
        self.memory[start..start + bytes.len()].copy_from_slice(bytes);
        self
    }
}

impl Mos6502Bus for FakeBus {
    fn read(&mut self, address: u16) -> u8 {
        self.log.push(Access::Read(address));
        self.memory[usize::from(address)]
    }

    fn write(&mut self, address: u16, value: u8) {
        self.log.push(Access::Write(address, value));
        self.memory[usize::from(address)] = value;
    }

    fn lines(&self) -> Lines {
        self.lines
    }
}

fn run(cpu: &mut Mos6502, bus: &mut FakeBus, ticks: usize) {
    for _ in 0..ticks {
        cpu.tick(bus);
    }
}

#[test]
fn new_cpu_starts_in_reset() {
    let s = Mos6502::new().snapshot();
    assert_eq!((s.phase, s.cycle), (Phase::Reset, 0));
}

#[test]
fn reset_reads_the_vector_on_cycles_6_and_7() {
    let mut bus = FakeBus::new().load(0xFFFc, &[0x00, 0xF0]);
    let mut cpu = Mos6502::new();

    run(&mut cpu, &mut bus, 7);
    assert_eq!(bus.log.len(), 7);
    assert_eq!(bus.log[5..], [Access::Read(0xFFFC), Access::Read(0xFFFD)]);
}

#[test]
fn reset_loads_pc_from_the_vector() {
    let mut bus = FakeBus::new().load(0xFFFc, &[0x34, 0xF2]);
    let mut cpu = Mos6502::new();

    run(&mut cpu, &mut bus, 7);

    let s=cpu.snapshot();
    assert_eq!(s.registers.pc, 0xF234);
    assert_eq!(s.phase, Phase::FetchOpcode);
}

#[test]
fn first_tick_after_reset_fetches_the_opcode() {
    let mut bus = FakeBus::new()
        .load(0xFFFC, &[0x34, 0xF2])
        .load(0xF234, &[0xEA]);         // NOP
    let mut cpu = Mos6502::new();
    run(&mut cpu, &mut bus, 7);
    assert_eq!(cpu.snapshot().cycle, 0);

    run(&mut cpu, &mut bus, 1);

    assert_eq!(bus.log.last(), Some(&Access::Read(0xF234)));
    let s = cpu.snapshot();
    assert_eq!(s.registers.pc, 0xF235);
    assert_eq!((s.phase, s.cycle), (Phase::Execute, 1));
}

#[test]
fn nop_takes_two_cycles() {
    let mut bus = FakeBus::new()
        .load(0xFFFC, &[0x34, 0xF2])
        .load(0xF234, &[0xEA]);
    let mut cpu = Mos6502::new();
    run(&mut cpu, &mut bus, 8);

    run(&mut cpu, &mut bus, 1);

    assert_eq!(bus.log.len(), 9);
    assert_eq!(bus.log.last(), Some(&Access::Read(0xF235)));
    let s = cpu.snapshot();
    assert_eq!(s.registers.pc, 0xF235);
    assert_eq!((s.phase, s.cycle), (Phase::FetchOpcode, 0));
}