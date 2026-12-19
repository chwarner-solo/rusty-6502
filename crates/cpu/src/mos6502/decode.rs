use crate::mos6502::decode::AddressMode::Immediate;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation { Jam, Nop, Lda}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressMode { Implied, Immediate, ZeroPage, Absolute}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    pub operation: Operation,
    pub mode: AddressMode,
}

const fn instr(operation: Operation, mode: AddressMode) -> Instruction {
    Instruction { operation, mode }
}

const fn build_table() -> [Instruction; 256] {
    use AddressMode::*;
    use Operation::*;

    let mut t = [instr(Jam, Implied); 256];
    t[0xEA] = instr(Nop, Implied);
    t[0xA9] = instr(Lda, Immediate);
    t[0xA5] = instr(Lda, ZeroPage);
    t[0xAD] = instr(Lda, Absolute);
    t
}

const TABLE: [Instruction; 256] = build_table();
pub fn decode(opcode: u8) -> Instruction {
    TABLE[usize::from(opcode)]
}

#[cfg(test)]
mod tests {
    use crate::mos6502::decode::AddressMode::Implied;
    use super::*;

    #[test]
    fn decodes_opcodes() {
        use AddressMode::*;
        use Operation::*;

        let cases = [
            (0xEA, Nop, Implied),
            (0xA9, Lda, Immediate),
            (0xA5, Lda, ZeroPage),
            (0xAD, Lda, Absolute),
            (0x02, Jam, Implied),
        ];

        for (opcode, operation, mode) in cases {
            let i = decode(opcode);
            assert_eq!((i.operation,i.mode), (operation, mode), "opcode {opcode:#04X}");
        }
    }
}