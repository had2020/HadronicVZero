Hadronic

instruction is 16bits;
opcode [0-5bits], // 64 instructions
distReg [5-8bits, // full range
argRegA [9-13bits], // full range
argRegB [13-15bits], // will only be able to edit first 8 registers

BTB buffer will be moderitely overloaded with a 64 instruction dispatch match

registers will be u64 and saterate at numerical bounds for all operations.

The machine will have access to a small arena which is 256 bytes big, via using register ptrs with specfic operations.

Instruction Set Architechure:
pub enum Opcode {
	MOV,
	JMP,
	JMPI,
	INCPC,
	DECPC,
	INCPCI,
	DECPCI,
	LABEL,
	CALLLABEL,
	// branching
	BLZ,
	BGZ,
	BEZ,
	BNEZ,
	BELZ,
	BEGZ,
	BL,
	BLE,
	BG,
	BGE,
	BE,
	BNE,
	// intermedite branching
	BLI,
	BLEI,
	BGI,
	BGEI,
	BEI,
	BNEI,
	// bitwise arithmetric
	AND,
	NOT,
	OR,
	XOR,
	POPCNT,
	CLZ,
	SHL,
	SHR,
	ROTL,
	ROTR,
	// bitwise intermedite bitwise arithmetric
	ANDI,
	NOTI,
	ORI,
	XORI,
	POPCNTI,
	CLZI,
	SHLI,
	SHRI,
	ROTLI,
	ROTRI,
	// uncommon bitwise
	RBIT,
	PDEP,
	PEXT,
	BZHI,
	BLSI,
	BLSMSK,
	BLSR,
	// arithmetric
	ADD,
	SUB,
	MUL,
	DIV,
	
	
}
