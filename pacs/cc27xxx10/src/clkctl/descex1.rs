#[doc = "Register `DESCEX1` reader"]
pub type R = crate::R<Descex1Spec>;
#[doc = "IP status on device\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hsm {
    #[doc = "1: IP is available"]
    IpAvail = 1,
    #[doc = "0: IP is unavailable"]
    IpUnavail = 0,
}
impl From<Hsm> for bool {
    #[inline(always)]
    fn from(variant: Hsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HSM` reader - IP status on device"]
pub type HsmR = crate::BitReader<Hsm>;
impl HsmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hsm {
        match self.bits {
            true => Hsm::IpAvail,
            false => Hsm::IpUnavail,
        }
    }
    #[doc = "IP is available"]
    #[inline(always)]
    pub fn is_ip_avail(&self) -> bool {
        *self == Hsm::IpAvail
    }
    #[doc = "IP is unavailable"]
    #[inline(always)]
    pub fn is_ip_unavail(&self) -> bool {
        *self == Hsm::IpUnavail
    }
}
#[doc = "IP status on device\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apu {
    #[doc = "1: IP is available"]
    IpAvail = 1,
    #[doc = "0: IP is unavailable"]
    IpUnavail = 0,
}
impl From<Apu> for bool {
    #[inline(always)]
    fn from(variant: Apu) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `APU` reader - IP status on device"]
pub type ApuR = crate::BitReader<Apu>;
impl ApuR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Apu {
        match self.bits {
            true => Apu::IpAvail,
            false => Apu::IpUnavail,
        }
    }
    #[doc = "IP is available"]
    #[inline(always)]
    pub fn is_ip_avail(&self) -> bool {
        *self == Apu::IpAvail
    }
    #[doc = "IP is unavailable"]
    #[inline(always)]
    pub fn is_ip_unavail(&self) -> bool {
        *self == Apu::IpUnavail
    }
}
#[doc = "IP status on device\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mcan {
    #[doc = "1: IP is available"]
    IpAvail = 1,
    #[doc = "0: IP is unavailable"]
    IpUnavail = 0,
}
impl From<Mcan> for bool {
    #[inline(always)]
    fn from(variant: Mcan) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MCAN` reader - IP status on device"]
pub type McanR = crate::BitReader<Mcan>;
impl McanR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mcan {
        match self.bits {
            true => Mcan::IpAvail,
            false => Mcan::IpUnavail,
        }
    }
    #[doc = "IP is available"]
    #[inline(always)]
    pub fn is_ip_avail(&self) -> bool {
        *self == Mcan::IpAvail
    }
    #[doc = "IP is unavailable"]
    #[inline(always)]
    pub fn is_ip_unavail(&self) -> bool {
        *self == Mcan::IpUnavail
    }
}
#[doc = "System radio feature availability\n\nValue on reset: 255"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ropt {
    #[doc = "255: All features available"]
    Max = 255,
}
impl From<Ropt> for u8 {
    #[inline(always)]
    fn from(variant: Ropt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ropt {
    type Ux = u8;
}
impl crate::IsEnum for Ropt {}
#[doc = "Field `ROPT` reader - System radio feature availability"]
pub type RoptR = crate::FieldReader<Ropt>;
impl RoptR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ropt> {
        match self.bits {
            255 => Some(Ropt::Max),
            _ => None,
        }
    }
    #[doc = "All features available"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Ropt::Max
    }
}
#[doc = "CAN IP feature availability\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Canopt {
    #[doc = "3: All features available"]
    Max = 3,
}
impl From<Canopt> for u8 {
    #[inline(always)]
    fn from(variant: Canopt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Canopt {
    type Ux = u8;
}
impl crate::IsEnum for Canopt {}
#[doc = "Field `CANOPT` reader - CAN IP feature availability"]
pub type CanoptR = crate::FieldReader<Canopt>;
impl CanoptR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Canopt> {
        match self.bits {
            3 => Some(Canopt::Max),
            _ => None,
        }
    }
    #[doc = "All features available"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Canopt::Max
    }
}
#[doc = "HSM IP feature availability.\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hsmopt {
    #[doc = "3: All features available"]
    Max = 3,
}
impl From<Hsmopt> for u8 {
    #[inline(always)]
    fn from(variant: Hsmopt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hsmopt {
    type Ux = u8;
}
impl crate::IsEnum for Hsmopt {}
#[doc = "Field `HSMOPT` reader - HSM IP feature availability."]
pub type HsmoptR = crate::FieldReader<Hsmopt>;
impl HsmoptR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Hsmopt> {
        match self.bits {
            3 => Some(Hsmopt::Max),
            _ => None,
        }
    }
    #[doc = "All features available"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Hsmopt::Max
    }
}
#[doc = "System SRAM availability\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sramsz {
    #[doc = "3: SRAM size set to level 3 (Max size)"]
    Sz3 = 3,
    #[doc = "2: SRAM size set to level 2"]
    Sz2 = 2,
    #[doc = "1: SRAM size set to level 1"]
    Sz1 = 1,
    #[doc = "0: SRAM size set to level 0 (Min size)"]
    Sz0 = 0,
}
impl From<Sramsz> for u8 {
    #[inline(always)]
    fn from(variant: Sramsz) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sramsz {
    type Ux = u8;
}
impl crate::IsEnum for Sramsz {}
#[doc = "Field `SRAMSZ` reader - System SRAM availability"]
pub type SramszR = crate::FieldReader<Sramsz>;
impl SramszR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sramsz {
        match self.bits {
            3 => Sramsz::Sz3,
            2 => Sramsz::Sz2,
            1 => Sramsz::Sz1,
            0 => Sramsz::Sz0,
            _ => unreachable!(),
        }
    }
    #[doc = "SRAM size set to level 3 (Max size)"]
    #[inline(always)]
    pub fn is_sz3(&self) -> bool {
        *self == Sramsz::Sz3
    }
    #[doc = "SRAM size set to level 2"]
    #[inline(always)]
    pub fn is_sz2(&self) -> bool {
        *self == Sramsz::Sz2
    }
    #[doc = "SRAM size set to level 1"]
    #[inline(always)]
    pub fn is_sz1(&self) -> bool {
        *self == Sramsz::Sz1
    }
    #[doc = "SRAM size set to level 0 (Min size)"]
    #[inline(always)]
    pub fn is_sz0(&self) -> bool {
        *self == Sramsz::Sz0
    }
}
#[doc = "System flash availability\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Flashsz {
    #[doc = "3: Flash size set to level 3 (Max size)"]
    Sz3 = 3,
    #[doc = "2: Flash size set to level 2"]
    Sz2 = 2,
    #[doc = "1: Flash size set to level 1"]
    Sz1 = 1,
    #[doc = "0: Flash size set to level 0 (Min size)"]
    Sz0 = 0,
}
impl From<Flashsz> for u8 {
    #[inline(always)]
    fn from(variant: Flashsz) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Flashsz {
    type Ux = u8;
}
impl crate::IsEnum for Flashsz {}
#[doc = "Field `FLASHSZ` reader - System flash availability"]
pub type FlashszR = crate::FieldReader<Flashsz>;
impl FlashszR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Flashsz {
        match self.bits {
            3 => Flashsz::Sz3,
            2 => Flashsz::Sz2,
            1 => Flashsz::Sz1,
            0 => Flashsz::Sz0,
            _ => unreachable!(),
        }
    }
    #[doc = "Flash size set to level 3 (Max size)"]
    #[inline(always)]
    pub fn is_sz3(&self) -> bool {
        *self == Flashsz::Sz3
    }
    #[doc = "Flash size set to level 2"]
    #[inline(always)]
    pub fn is_sz2(&self) -> bool {
        *self == Flashsz::Sz2
    }
    #[doc = "Flash size set to level 1"]
    #[inline(always)]
    pub fn is_sz1(&self) -> bool {
        *self == Flashsz::Sz1
    }
    #[doc = "Flash size set to level 0 (Min size)"]
    #[inline(always)]
    pub fn is_sz0(&self) -> bool {
        *self == Flashsz::Sz0
    }
}
impl R {
    #[doc = "Bit 4 - IP status on device"]
    #[inline(always)]
    pub fn hsm(&self) -> HsmR {
        HsmR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - IP status on device"]
    #[inline(always)]
    pub fn apu(&self) -> ApuR {
        ApuR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - IP status on device"]
    #[inline(always)]
    pub fn mcan(&self) -> McanR {
        McanR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:15 - System radio feature availability"]
    #[inline(always)]
    pub fn ropt(&self) -> RoptR {
        RoptR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 17:18 - CAN IP feature availability"]
    #[inline(always)]
    pub fn canopt(&self) -> CanoptR {
        CanoptR::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bits 19:20 - HSM IP feature availability."]
    #[inline(always)]
    pub fn hsmopt(&self) -> HsmoptR {
        HsmoptR::new(((self.bits >> 19) & 3) as u8)
    }
    #[doc = "Bits 28:29 - System SRAM availability"]
    #[inline(always)]
    pub fn sramsz(&self) -> SramszR {
        SramszR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - System flash availability"]
    #[inline(always)]
    pub fn flashsz(&self) -> FlashszR {
        FlashszR::new(((self.bits >> 30) & 3) as u8)
    }
}
#[doc = "Extended Description Register 1. This register shows SVT IP availability, HW features and memory size configuration.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Descex1Spec;
impl crate::RegisterSpec for Descex1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`descex1::R`](R) reader structure"]
impl crate::Readable for Descex1Spec {}
#[doc = "`reset()` method sets DESCEX1 to value 0xf01e_ff70"]
impl crate::Resettable for Descex1Spec {
    const RESET_VALUE: u32 = 0xf01e_ff70;
}
