//! A struct that represents the CCFG flash region for CC27xx devices
//! This struct is used to initialize the CCFG region at application compile time
//! Details about the CCFG region can be found in the TRM, in the Device Configuration chapter.

use bitfield_struct::bitfield;

// Flash sector size constant (2KB for CC27xx)
const FLASH_1T_SECTOR_SIZE: usize = 2048;

/// Bootloader vector table pointer options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum BootloaderVtor {
    /// Use FCFG bootloader
    UseFcfg = 0xFFFFFFF0,
    /// Forbid bootloader
    Forbid = 0xFFFFFFFC,
    /// Undefined/unset
    Undefined = 0xFFFFFFFF,
}

impl BootloaderVtor {
    /// Convert to raw pointer
    pub const fn as_ptr(self) -> *const () {
        self as usize as *const ()
    }
}

/// Application vector table pointer options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum AppVtor {
    /// No application
    None = 0xFFFFFFFF,
}

impl AppVtor {
    /// Convert to raw pointer
    pub const fn as_ptr(self) -> *const () {
        self as usize as *const ()
    }
}

/// Permission values for CCFG fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Permission {
    /// Allow the operation
    Allow = 0xA,
    /// Forbid the operation
    Forbid = 0x0,
}

/// Debug authorization values
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DebugAuth {
    /// Require password authentication
    RequireAuth = 0xA5,
    /// Debug port is open
    DebugOpen = 0x5A,
    /// Only non-invasive debug allowed
    OnlyNonInvasive = 0xC3,
    /// Debug is forbidden
    DebugForbid = 0x00,
}

/// SACI timeout exponent values
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SaciTimeoutExp {
    /// Infinite timeout (no timeout)
    Infinite = 0,
    /// 1 second timeout
    OneSecond = 4,
    /// 8 second timeout
    EightSeconds = 7,
}

/// Serial ROM bootloader parameters
#[bitfield(u32)]
pub struct SerialRomBldrParam {
    /// Enable bootloader
    pub bldr_enabled: bool,
    /// Enable pin trigger
    pub pin_trigger_enabled: bool,
    /// Pin trigger level configuration
    pub pin_trigger_level: bool,
    /// Reserved
    #[bits(13)]
    pub res0: u16,
    /// DIO pin number for pin trigger
    #[bits(6)]
    pub pin_trigger_dio: u8,
    /// Reserved
    #[bits(2)]
    pub res1: u8,
    /// Serial I/O configuration index
    #[bits(3)]
    pub serial_io_cfg_index: u8,
    /// Reserved
    #[bits(5)]
    pub res2: u8,
}

/// Bootloader/application configuration \[0\]: length 16B
#[repr(C)]
pub struct BootCfg {
    /// Pointer to user bootloader vector table
    pub p_bldr_vtor: *const (),
    /// Parameter passed to bootloader
    pub bldr_param: SerialRomBldrParam,
    /// Pointer to application VTOR table
    pub p_app_vtor: *const (),
    /// CRC32 checksum
    pub crc32: u32,
}

// Safety: BootCfg is a compile-time constant and can be safely shared between threads
unsafe impl Send for BootCfg {}
unsafe impl Sync for BootCfg {}

/// Device permissions \[24\]: length 4 B
/// This is maximally-restrictive combined with similar fields in FCFG and SCFG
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

/// Miscellaneous fields \[28\]: length 4B
#[bitfield(u32)]
pub struct Misc {
    /// SACI timeout exponent (0=infinite, else (2^saciTimeoutExp)*64 ms)
    #[bits(3)]
    pub saci_timeout_exp: u8,
    /// Override SACI timeout from FCFG
    pub saci_timeout_override: bool,
    /// Allow main app erase (extension of permissions)
    #[bits(4)]
    pub allow_main_app_erase: u8,
    /// Reserved
    #[bits(24)]
    pub res0: u32,
}

/// Write/erase protection configuration
#[repr(C)]
pub struct WriteEraseProt {
    /// Sticky-0 bits written to VIMS.WEPRA (sectors 0-31, 1/bit)
    pub main_sectors_0_31: u32,
    /// Sticky-0 bits written to VIMS.WEPRB(0) (sectors 32-255, 8/bit)
    pub main_sectors_32_255: u32,
    /// Sticky-0 bits written to VIMS.WEPRB1 (sectors 256-511, 8/bit)
    pub main_sectors_256_511: u32,
    /// Sticky-0 bit written to VIMS.WEPRAUX
    pub aux_sectors: u32,
}

/// Read protection configuration
#[bitfield(u32)]
pub struct ReadProt {
    /// Sticky-0 bits written to VIMS.RDPRMN (0-4 2K blocks at beginning of main)
    #[bits(4)]
    pub main_sectors: u8,
    /// Reserved
    #[bits(4)]
    pub res0: u8,
    /// Sticky-0 bits written to VIMS.RDPRNMN (watermark at end-x*16B)
    #[bits(6)]
    pub ccfg_sector: u8,
    /// Reserved
    #[bits(18)]
    pub res1: u32,
}

/// Chip erase retain configuration
#[repr(C)]
pub struct ChipEraseRetain {
    /// Set bits (sectors 0-31, 1/bit) define what a chip erase command can optionally retain
    pub main_sectors_0_31: u32,
    /// Set bits (sectors 32-255, 8/bit) define what a chip erase command can optionally retain
    pub main_sectors_32_255: u32,
    /// Set bits (sectors 256-511, 8/bit) define what a chip erase command can optionally retain
    pub main_sectors_256_511: u32,
}

/// Flash protection \[32\]: length 32 B
/// This is maximally-restrictive combined with similar field in FCFG
#[repr(C)]
pub struct FlashProt {
    /// Write/erase protection configuration
    pub write_erase_prot: WriteEraseProt,
    /// Read protection configuration
    pub read_prot: ReadProt,
    /// Chip erase retain configuration
    pub chip_erase_retain: ChipEraseRetain,
}

/// User record (programmable also through separate SACI command), no dependencies in boot code
/// User record size is fixed at 128 B. Last word assumed to be CRC over first 124 B (optional)
#[repr(C)]
pub struct UserRecord {
    /// Generic 32b record layout (31 words)
    pub val32: [u32; 31],
    /// CRC field across first 124B of userRecord (supported by SACI verifyCcfg command)
    pub crc32: u32,
}

/// Debug configuration and password [End-48]: length 48B
#[repr(C)]
pub struct DebugCfg {
    /// Debug authorization requirements
    /// - 0xA5 = Require password
    /// - 0x5A = Debug open
    /// - 0xC3 = Only non-invasive debug
    /// - 0x00 = Debug forbidden
    pub authorization: u8,
    /// Reserved
    pub res0: [u8; 43],
    /// CRC32 of previous fields in debugCfg
    pub crc32: u32,
}

/// CCFG sector data structure definition
/// This structure should be allocated at the base of CCFG section defined in
/// the linker file.
#[repr(C)]
pub struct Ccfg {
    /// Bootloader/application configuration \[0\]: length 16B
    pub boot_cfg: BootCfg,
    /// Reserved \[16\]: length 8 B
    pub res0: [u32; 2],
    /// Device permissions \[24\]: length 4 B
    /// This is maximally-restrictive combined with similar field in FCFG
    pub permissions: Permissions,
    /// Miscellaneous fields \[28\]: length 4B
    pub misc: Misc,
    /// Flash protection \[32\]: length 32 B
    /// This is maximally-restrictive combined with similar field in FCFG
    pub flash_prot: FlashProt,
    /// Optional HW initialization copy-list \[64\]: length x B
    /// Copy list applied before user application is entered. May be used by customer/SYSCFG to
    /// initialize hardware right before application is entered.
    /// Also used to pad out CCFG to correct size
    pub hw_init_copy_list: [u32; (FLASH_1T_SECTOR_SIZE / 4) - 61],
    /// CRC of content after bootCfg through hwInitCopyList [End-180]: length 4B
    pub crc32: u32,
    /// User record (programmable also through separate SACI command), no dependencies in boot code
    /// User record size is fixed at 128 B. Last word assumed to be CRC over first 124 B (optional)
    pub user_record: UserRecord,
    /// Debug configuration and password [End-48]: length 48B
    pub debug_cfg: DebugCfg,
}

impl Ccfg {
    // No Default: the value is built in a const context and needs update_crcs()
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Ccfg {
            boot_cfg: BootCfg {
                // Use FCFG bootloader (0xFFFFFFF0)
                p_bldr_vtor: BootloaderVtor::UseFcfg.as_ptr(),
                bldr_param: SerialRomBldrParam::new()
                    .with_bldr_enabled(false)
                    .with_pin_trigger_enabled(false)
                    .with_pin_trigger_level(false)
                    .with_res0(0)
                    .with_pin_trigger_dio(0)
                    .with_res1(0)
                    .with_serial_io_cfg_index(0)
                    .with_res2(0),
                p_app_vtor: core::ptr::null(),
                // CRC32 - will be calculated by update_crcs()
                crc32: 0x00000000,
            },
            res0: [0xFFFFFFFF; 2],
            permissions: Permissions::new()
                .with_allow_return_to_factory(Permission::Allow as u8)
                .with_allow_fake_stby(Permission::Allow as u8)
                .with_allow_tools_client_mode(Permission::Allow as u8)
                .with_allow_chip_erase(Permission::Allow as u8)
                .with_allow_flash_program(Permission::Allow as u8)
                .with_allow_flash_verify(Permission::Allow as u8)
                .with_allow_energy_trace(Permission::Allow as u8)
                .with_allow_debug_port(Permission::Allow as u8),
            misc: Misc::new()
                // saciTimeoutOverride = 0 (don't override FCFG)
                // saciTimeoutExp = 0 (not used when override is 0)
                .with_saci_timeout_exp(SaciTimeoutExp::Infinite as u8)
                .with_saci_timeout_override(false)
                .with_allow_main_app_erase(Permission::Allow as u8)
                .with_res0(0),
            flash_prot: FlashProt {
                write_erase_prot: WriteEraseProt {
                    main_sectors_0_31: 0xFFFFFFFF,
                    main_sectors_32_255: 0xFFFFFFFF,
                    main_sectors_256_511: 0xFFFFFFFF,
                    // ccfgSector, fcfgSector, engrSector, scfgSector, vlogSector = 0
                    aux_sectors: 0x00000000,
                },
                read_prot: ReadProt::new()
                    .with_main_sectors(0xF)
                    .with_res0(0)
                    .with_ccfg_sector(0x3F)
                    .with_res1(0),
                chip_erase_retain: ChipEraseRetain {
                    main_sectors_0_31: 0x00000000,
                    main_sectors_32_255: 0x00000000,
                    // 0xFC000000 for main_sectors_256_511
                    main_sectors_256_511: 0xFC000000,
                },
            },
            // hwInitCopyList - terminated with 0x00000000
            hw_init_copy_list: [0x00000000; (FLASH_1T_SECTOR_SIZE / 4) - 61],
            // CRC32 - will be calculated by update_crcs()
            crc32: 0x00000000,
            // No user record in default configuration
            user_record: UserRecord {
                val32: [0x00000000; 31],
                crc32: 0x00000000,
            },
            debug_cfg: DebugCfg {
                authorization: DebugAuth::DebugOpen as u8,
                // Reserved bytes should be 0x00 for debugCfg
                res0: [0x00; 43],
                // CRC32 - will be calculated by update_crcs()
                crc32: 0x00000000,
            },
        }
    }

    const fn calc_crc32(data: &[u8]) -> u32 {
        const CRC: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);
        CRC.checksum(data)
    }

    /// Update the CRCs in the CCFG structure
    /// This function computes CRC32 checksums over specific fields and must be
    /// called after creating/modifying the CCFG structure.
    pub const fn update_crcs(mut self) -> Self {
        // Calculate CRC32 for boot_cfg (first 12 bytes, excluding CRC field)
        let boot_cfg_bytes = unsafe {
            core::slice::from_raw_parts(
                &self.boot_cfg as *const _ as *const u8,
                core::mem::size_of::<BootCfg>() - 4, // Exclude CRC field
            )
        };
        self.boot_cfg.crc32 = Self::calc_crc32(boot_cfg_bytes);

        // Calculate CRC32 over res0, permissions, misc, flash_prot, and hw_init_copy_list
        let main_bytes = unsafe {
            core::slice::from_raw_parts(
                &self.res0 as *const _ as *const u8,
                core::mem::size_of::<[u32; 2]>() +                    // res0
                core::mem::size_of::<Permissions>() +                  // permissions
                core::mem::size_of::<Misc>() +                         // misc
                core::mem::size_of::<FlashProt>() +                    // flash_prot
                core::mem::size_of::<[u32; (FLASH_1T_SECTOR_SIZE / 4) - 61]>(), // hw_init_copy_list
            )
        };
        self.crc32 = Self::calc_crc32(main_bytes);

        // Calculate CRC32 for user_record (first 124 bytes, excluding CRC field)
        let user_bytes = unsafe {
            core::slice::from_raw_parts(
                &self.user_record as *const _ as *const u8,
                core::mem::size_of::<UserRecord>() - 4, // Exclude CRC field
            )
        };
        self.user_record.crc32 = Self::calc_crc32(user_bytes);

        // Calculate CRC32 for debug_cfg (first 44 bytes, excluding CRC field)
        let debug_bytes = unsafe {
            core::slice::from_raw_parts(
                &self.debug_cfg as *const _ as *const u8,
                core::mem::size_of::<DebugCfg>() - 4, // Exclude CRC field
            )
        };
        self.debug_cfg.crc32 = Self::calc_crc32(debug_bytes);

        self
    }
}

// Safety: Ccfg is a compile-time constant and can be safely shared between threads
unsafe impl Send for Ccfg {}
unsafe impl Sync for Ccfg {}
