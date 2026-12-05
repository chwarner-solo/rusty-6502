#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Lines {
    pub reset: bool,
    pub irq: bool,
    pub nmi: bool,
    pub halt: bool,
}

pub trait Mos6502Bus {
    fn read(&mut self, address: u16) -> u8;
    fn write(&mut self, address: u16, value: u8);
    fn lines(&self) -> Lines;
}