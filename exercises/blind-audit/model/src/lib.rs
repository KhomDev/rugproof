// A pure-Rust model of the Solana account model shared by every blind target.
// Nothing here talks to a validator or a network: it is the smallest set of
// types a target program needs so the exercises run anywhere and cannot be
// pointed at a live cluster.

pub use borsh::{BorshDeserialize, BorshSerialize};

/// A 32-byte address, like `solana_program::pubkey::Pubkey`.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    BorshSerialize,
    BorshDeserialize,
)]
pub struct Pubkey(pub [u8; 32]);

impl Pubkey {
    pub const fn new_from_byte(b: u8) -> Self {
        Pubkey([b; 32])
    }
}

/// The System Program owns every plain wallet (all-zero id, as on Solana).
pub const SYSTEM_PROGRAM_ID: Pubkey = Pubkey([0; 32]);

/// Stand-in program and sysvar ids (toy values, not the real base58 keys).
pub const TOKEN_PROGRAM_ID: Pubkey = Pubkey::new_from_byte(0x70);
pub const TOKEN_2022_PROGRAM_ID: Pubkey = Pubkey::new_from_byte(0x72);
pub const INSTRUCTIONS_SYSVAR_ID: Pubkey = Pubkey::new_from_byte(0x51);
pub const CLOCK_SYSVAR_ID: Pubkey = Pubkey::new_from_byte(0x52);

/// What a program sees for each account in an instruction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountInfo {
    pub key: Pubkey,
    pub owner: Pubkey,
    pub lamports: u64,
    pub data: Vec<u8>,
    pub is_signer: bool,
    pub is_writable: bool,
    pub executable: bool,
}

impl AccountInfo {
    /// A read-only, non-signer account with `data_len` zero bytes.
    pub fn new(key: Pubkey, owner: Pubkey, lamports: u64, data_len: usize) -> Self {
        AccountInfo {
            key,
            owner,
            lamports,
            data: vec![0; data_len],
            is_signer: false,
            is_writable: false,
            executable: false,
        }
    }

    /// Mark the account as having signed the transaction.
    pub fn signer(mut self) -> Self {
        self.is_signer = true;
        self
    }

    /// Mark the account as writable in the transaction.
    pub fn writable(mut self) -> Self {
        self.is_writable = true;
        self
    }
}

/// The fields of an SPL Token mint that matter for these exercises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mint {
    pub decimals: u8,
    pub supply: u64,
    pub mint_authority: Option<Pubkey>,
    pub freeze_authority: Option<Pubkey>,
}

/// The fields of an SPL Token account that matter for these exercises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenAccount {
    pub mint: Pubkey,
    /// The wallet (or PDA) that controls this token account.
    pub owner: Pubkey,
    pub amount: u64,
    pub delegate: Option<Pubkey>,
    pub delegated_amount: u64,
    pub is_frozen: bool,
}

/// Errors a native-style (guide 01) target can return.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgramError {
    MissingRequiredSignature,
    AccountNotWritable,
    IncorrectProgramId,
    NotEnoughAccountKeys,
    InvalidInstructionData,
    InvalidAccountData,
    AccountAlreadyInitialized,
    AccountNotRentExempt,
    ArithmeticOverflow,
    InvalidAuthority,
    RuntimeViolation,
}

/// Errors a token/CPI-style (guide 03) target can return.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityError {
    IllegalOwner,
    DuplicateAccount,
    MintMismatch,
    OwnerMismatch,
    MintDecimalsMismatch,
    AccountFrozen,
    InsufficientFunds,
    MissingRequiredSignature,
    OwnerOrDelegateRequired,
    ArbitraryCpi,
    InvalidSysvar,
    AlreadyInitialized,
    AccountClosed,
    Uninitialized,
    InvalidArgument,
    Overflow,
}
