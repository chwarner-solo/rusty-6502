pub mod mos6502;

pub trait Inspect {
    type Snapshot;
    fn snapshot(&mut self) -> Self::Snapshot;
}

pub trait Cpu<B: ?Sized>: Inspect {
    fn tick(&mut self, system: &mut B);
}