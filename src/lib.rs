/// An EBPF instruction
#[derive(serde::Serialize, serde::Deserialize, autarkie::Grammar, Debug, Clone)]
pub struct FuzzInsn {
    /// Operation code.
    pub opc: u8,
    /// Destination register operand.
    pub dst: u8,
    /// Source register operand.
    pub src: u8,
    /// Offset operand.
    pub off: i16,
    /// Immediate value operand.
    pub imm: i64,
}
/// Autarkie's FuzzData
#[derive(serde::Serialize, serde::Deserialize, autarkie::Grammar, Debug, Clone)]
pub struct FuzzData {
    // list of instructions.
    pub insns: Vec<FuzzInsn>,
    // Initial data for the interpreter's Stack
    pub mem: Vec<u8>
}

/// Implement necessary traits for LibAFL
autarkie::fuzz_libfuzzer!(FuzzData);
