//! A struct that represents the SCFG flash region for CC27xx devices
//! This struct is used to initialize the SCFG region at application compile time
//! Details about the SCFG region can be found in the TRM, in the Device Configuration chapter.
//! SCFG is a new addition for CC27xx devices, providing secure configuration options.
//!
//! The SCFG structure is 1024 bytes total with the following layout:
//! - `0x000-0x01F`: HSM config - publicKeyHash (32 bytes)
//! - `0x020-0x077`: Debug auth config (88 bytes)
//! - `0x078-0x0A3`: Flash config (44 bytes)
//! - `0x0A4-0x0CF`: Secure boot config (44 bytes)
//! - `0x0D0-0x0D7`: Permissions (8 bytes)
//! - `0x0D8-0x0DB`: EM sensor config (4 bytes)
//! - `0x0DC`: Boot seed offset (1 byte)
//! - `0x0DD-0x0E3`: Reserved (7 bytes)
//! - `0x0E4-0x0E7`: CRC32 (4 bytes)
//! - `0x0E8-0x3FF`: Key ring config (792 bytes)

use bitfield_struct::bitfield;

/// Permission values for SCFG fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Permission {
    /// Allow the operation
    Allow = 0xA,
    /// Forbid the operation
    Forbid = 0x0,
}

/// Debug auth challenge lifetime options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum DebugAuthLifetime {
    /// Ephemeral lifetime (expires after reset)
    Ephemeral = 0xF1A1A5A5,
    /// Endless lifetime (persistent)
    Endless = 0x51445A5A,
}

/// Debug auth device constant options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum DebugAuthDeviceConst {
    /// Use device MAC address
    DeviceMac = 0x3262A5A5,
    /// Use zero constant
    Zero = 0x62BB5A5A,
}

/// Flash slot marker for undefined values
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum FlashSlotMarker {
    /// Undefined address or length
    Undefined = 0xFFFFFFFF,
}

/// Secure boot policy authentication method
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum PolicyAuthMethod {
    /// No authentication required
    NoAuth = 0x2F8EA5A5,
    /// Signature-based authentication
    Signature = 0x8B635A5A,
    /// Hash lock authentication
    HashLock = 0xA9F0C3C3,
}

/// Secure boot policy authentication algorithm
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum PolicyAuthAlgorithm {
    /// RSA 3K with SHA-256
    Rsa3kSha256 = 0x429CA5A5,
    /// ECDSA P-256 with SHA-256
    EcdsaP256Sha256 = 0x03B95A5A,
    /// ECDSA P-521 with SHA-512
    EcdsaP521Sha512 = 0x0C7FC3C3,
}

/// Secure boot policy mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum PolicyMode {
    /// Overwrite mode
    Overwrite = 0x92B1A5A5,
    /// XIP with revert enabled
    XipRevertEnabled = 0x15D45A5A,
    /// XIP with revert disabled
    XipRevertDisabled = 0x35AFC3C3,
}

/// EM sensor configuration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum EmSensorConfig {
    /// EM sensor enabled
    Enabled = 0xB306D9B1,
    /// EM sensor disabled
    Disabled = 0x9A33A1EF,
}

/// Boot seed offset configuration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BootSeedOffset {
    /// Boot seed disabled
    Disabled = 0xFF,
}

/// Key entry type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum KeyEntryType {
    /// Application key entry
    App = 0x3F68A5A5,
    /// Bootloader key entry
    Bootloader = 0x6C715A5A,
}

/// Key entry status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum KeyEntryStatus {
    /// Key entry is active
    Active = 0x59183D3B,
}

/// Number of key entries in key ring
pub const SCFG_KEY_HASH_RING_NUM: usize = 18;

/// HSM configuration \[0x00\]: length 32 bytes
/// Contains SHA-256 hash of customer owned public RSA key
#[repr(C)]
pub struct HsmCfg {
    /// SHA-256 hash of the Customer owned public RSA key
    /// This public key hash will be initialized, by ROM, into a HSM static asset
    pub public_key_hash: [u8; 32],
}

/// Debug auth secure/non-secure key structure (40 bytes)
#[repr(C)]
pub struct DebugAuthKey {
    /// 8B Key ID used for lookup in customer database
    pub key_id: [u8; 8],
    /// SHA-256 hash of the debug key
    pub public_key_hash: [u8; 32],
}

/// Challenge vector for debug auth (8 bytes)
#[repr(C)]
pub struct ChallengeVector {
    /// Lifetime: DebugAuthLifetime::Ephemeral or DebugAuthLifetime::Endless
    pub lifetime: u32,
    /// Device constant: DebugAuthDeviceConst::DeviceMac or DebugAuthDeviceConst::Zero
    pub device_const: u32,
}

/// Debug auth config \[0x20\]: length 88 bytes
#[repr(C)]
pub struct DebugAuthCfg {
    /// Secure key (40 bytes)
    pub secure_key: DebugAuthKey,
    /// Non-secure key (40 bytes)
    pub non_secure_key: DebugAuthKey,
    /// Challenge vector (8 bytes)
    pub challenge_vector: ChallengeVector,
}

/// Flash slot definition (8 bytes)
#[repr(C)]
pub struct FlashSlot {
    /// Slot address (FlashSlotMarker::Undefined if undefined)
    pub addr: u32,
    /// Slot length (FlashSlotMarker::Undefined if undefined)
    pub len: u32,
}

/// Flash layout (40 bytes)
#[repr(C)]
pub struct FlashLayout {
    /// Primary app slots (2 slots, 16 bytes)
    pub primary_app_slots: [FlashSlot; 2],
    /// Secondary app slots (2 slots, 16 bytes)
    pub secondary_app_slots: [FlashSlot; 2],
    /// Bootloader slot (8 bytes)
    pub bldr_slot: FlashSlot,
}

/// Flash config \[0x78\]: length 44 bytes
#[repr(C)]
pub struct FlashCfg {
    /// Flash layout (40 bytes)
    pub flash_layout: FlashLayout,
    /// Reserved (4 bytes)
    pub res0: [u8; 4],
}

/// Secure boot policy config (12 bytes)
#[repr(C)]
pub struct PolicyCfg {
    /// Auth method: PolicyAuthMethod::NoAuth, PolicyAuthMethod::Signature, or PolicyAuthMethod::HashLock
    pub auth_method: u32,
    /// Auth algorithm: PolicyAuthAlgorithm::Rsa3kSha256, and so on
    pub auth_algorithm: u32,
    /// Mode: PolicyMode::Overwrite, PolicyMode::XipRevertEnabled, or PolicyMode::XipRevertDisabled
    pub mode: u32,
}

/// Secure boot config \[0xA4\]: length 44 bytes
#[repr(C)]
pub struct SecBootCfg {
    /// Secure boot policy config (12 bytes)
    pub policy_cfg: PolicyCfg,
    /// SHA-256 hash of the key update key (32 bytes)
    pub key_update_key_hash: [u8; 32],
}

/// Device permissions \[0xD0\]: length 8 bytes
/// This is maximally-restrictive combined with similar field in FCFG & CCFG
#[bitfield(u32)]
pub struct Permissions {
    /// Allow return to factory mode
    #[bits(4)]
    pub allow_return_to_factory: u8,
    /// Allow fake standby mode
    #[bits(4)]
    pub allow_fake_stby: u8,
    /// Allow tools client mode
    #[bits(4)]
    pub allow_tools_client_mode: u8,
    /// Allow chip erase
    #[bits(4)]
    pub allow_chip_erase: u8,
    /// Allow flash programming
    #[bits(4)]
    pub allow_flash_program: u8,
    /// Allow flash verification
    #[bits(4)]
    pub allow_flash_verify: u8,
    /// Allow energy trace
    #[bits(4)]
    pub allow_energy_trace: u8,
    /// Allow debug port access
    #[bits(4)]
    pub allow_debug_port: u8,
}

/// Permissions word 1 (additional permissions)
#[bitfield(u32)]
pub struct PermissionsExt {
    /// Allow main app erase
    #[bits(4)]
    pub allow_main_app_erase: u8,
    /// Reserved
    #[bits(28)]
    pub res0: u32,
}

/// Key ring entry (44 bytes)
#[repr(C)]
pub struct KeyRingEntry {
    /// SHA-256 hash of public key (32 bytes)
    pub key_hash: [u8; 32],
    /// Type: KeyEntryType::App or KeyEntryType::Bootloader
    pub entry_type: u32,
    /// CRC32 across key_hash through entry_type
    pub crc32: u32,
    /// Status: KeyEntryStatus::Active (not covered by crc32)
    pub status: u32,
}

impl KeyRingEntry {
    /// Create an undefined/empty key entry (all 0xFF)
    pub const fn undefined() -> Self {
        KeyRingEntry {
            key_hash: [0xFF; 32],
            entry_type: 0xFFFFFFFF,
            crc32: 0xFFFFFFFF,
            status: 0xFFFFFFFF,
        }
    }

    /// Create a zeroed/invalid key entry (all 0x00)
    /// Used to permanently disallow future key updates
    pub const fn zeroed() -> Self {
        KeyRingEntry {
            key_hash: [0x00; 32],
            entry_type: 0x00000000,
            crc32: 0x00000000,
            status: 0x00000000,
        }
    }
}

/// Key ring config \[0xE8\]: length 792 bytes
#[repr(C)]
pub struct KeyRingCfg {
    /// Key entries (18 entries of 44 bytes each = 792 bytes)
    pub key_entries: [KeyRingEntry; SCFG_KEY_HASH_RING_NUM],
}

/// SCFG sector data structure definition
/// This structure should be allocated at the base of SCFG section defined in
/// the linker file.
/// Size: 1024 bytes (0x400)
#[repr(C)]
pub struct Scfg {
    /// HSM configuration [0x00-0x1F]: 32 bytes
    pub hsm_cfg: HsmCfg,
    /// Debug auth config [0x20-0x77]: 88 bytes
    pub debug_auth_cfg: DebugAuthCfg,
    /// Flash config [0x78-0xA3]: 44 bytes
    pub flash_cfg: FlashCfg,
    /// Secure boot config [0xA4-0xCF]: 44 bytes
    pub sec_boot_cfg: SecBootCfg,
    /// Device permissions [0xD0-0xD3]: 4 bytes
    pub permissions: Permissions,
    /// Device permissions extended [0xD4-0xD7]: 4 bytes
    pub permissions_ext: PermissionsExt,
    /// EM sensor config [0xD8-0xDB]: 4 bytes
    pub em_sensor_cfg: u32,
    /// Boot seed offset \[0xDC\]: 1 byte
    pub boot_seed_offset: u8,
    /// Reserved [0xDD-0xE3]: 7 bytes
    pub res0: [u8; 7],
    /// CRC32 across hsm_cfg through res0 [0xE4-0xE7]: 4 bytes
    pub crc32: u32,
    /// Key ring config [0xE8-0x3FF]: 792 bytes
    pub key_ring_cfg: KeyRingCfg,
}

impl Scfg {
    // No Default: the value is built in a const context and needs update_crcs()
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Scfg {
            // HSM config - all 0xFF (undefined public key hash)
            hsm_cfg: HsmCfg {
                public_key_hash: [0xFF; 32],
            },
            // Debug auth config - default values for non-secure boot
            debug_auth_cfg: DebugAuthCfg {
                secure_key: DebugAuthKey {
                    key_id: [0xFF; 8],
                    public_key_hash: [0xFF; 32],
                },
                non_secure_key: DebugAuthKey {
                    key_id: [0xFF; 8],
                    public_key_hash: [0xFF; 32],
                },
                challenge_vector: ChallengeVector {
                    lifetime: DebugAuthLifetime::Ephemeral as u32,
                    device_const: DebugAuthDeviceConst::DeviceMac as u32,
                },
            },
            // Flash config - all slots undefined
            flash_cfg: FlashCfg {
                flash_layout: FlashLayout {
                    primary_app_slots: [
                        FlashSlot {
                            addr: FlashSlotMarker::Undefined as u32,
                            len: FlashSlotMarker::Undefined as u32,
                        },
                        FlashSlot {
                            addr: FlashSlotMarker::Undefined as u32,
                            len: FlashSlotMarker::Undefined as u32,
                        },
                    ],
                    secondary_app_slots: [
                        FlashSlot {
                            addr: FlashSlotMarker::Undefined as u32,
                            len: FlashSlotMarker::Undefined as u32,
                        },
                        FlashSlot {
                            addr: FlashSlotMarker::Undefined as u32,
                            len: FlashSlotMarker::Undefined as u32,
                        },
                    ],
                    bldr_slot: FlashSlot {
                        addr: FlashSlotMarker::Undefined as u32,
                        len: FlashSlotMarker::Undefined as u32,
                    },
                },
                res0: [0x00; 4],
            },
            // Secure boot config - no auth (secure boot disabled)
            sec_boot_cfg: SecBootCfg {
                policy_cfg: PolicyCfg {
                    auth_method: PolicyAuthMethod::NoAuth as u32,
                    auth_algorithm: PolicyAuthAlgorithm::Rsa3kSha256 as u32,
                    mode: PolicyMode::XipRevertDisabled as u32,
                },
                key_update_key_hash: [0xFF; 32],
            },
            // Permissions - all allowed (0xAAAAAAAA)
            permissions: Permissions::new()
                .with_allow_return_to_factory(Permission::Allow as u8)
                .with_allow_fake_stby(Permission::Allow as u8)
                .with_allow_tools_client_mode(Permission::Allow as u8)
                .with_allow_chip_erase(Permission::Allow as u8)
                .with_allow_flash_program(Permission::Allow as u8)
                .with_allow_flash_verify(Permission::Allow as u8)
                .with_allow_energy_trace(Permission::Allow as u8)
                .with_allow_debug_port(Permission::Allow as u8),
            // Permissions extended - allow main app erase
            permissions_ext: PermissionsExt::new()
                .with_allow_main_app_erase(Permission::Allow as u8)
                .with_res0(0),
            // EM sensor config - enabled
            em_sensor_cfg: EmSensorConfig::Enabled as u32,
            // Boot seed offset - disabled
            boot_seed_offset: BootSeedOffset::Disabled as u8,
            // Reserved - all zeros
            res0: [0x00; 7],
            // CRC32 - set to 0, calculated by post-build tool or update_crcs()
            crc32: 0x00000000,
            // Key ring config - all entries zeroed (disallows future key updates)
            key_ring_cfg: KeyRingCfg {
                key_entries: [
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                    KeyRingEntry::zeroed(),
                ],
            },
        }
    }

    const fn calc_crc32(data: &[u8]) -> u32 {
        const CRC: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);
        CRC.checksum(data)
    }

    /// Update the CRC in the SCFG structure
    /// This function computes CRC32 checksum over hsm_cfg through res0 (0x00 to 0xE3)
    /// and stores it in crc32 field (0xE4)
    pub const fn update_crcs(mut self) -> Self {
        // Calculate CRC32 over content from hsm_cfg to res0 (0x00 to 0xE3, 228 bytes)
        let content_bytes = unsafe {
            core::slice::from_raw_parts(
                &self as *const _ as *const u8,
                228, // 0xE4 bytes from start
            )
        };
        self.crc32 = Self::calc_crc32(content_bytes);
        self
    }
}

// Safety: Scfg is a compile-time constant and can be safely shared between threads
unsafe impl Send for Scfg {}
unsafe impl Sync for Scfg {}
