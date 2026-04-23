#[doc = "Register `SPECIAL_AUTH` reader"]
pub type R = crate::R<SpecialAuthSpec>;
#[doc = "Indicates status of SECAP\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Secapen {
    #[doc = "1: Enable SEC-AP"]
    En = 1,
    #[doc = "0: Disable SEC-AP"]
    Dis = 0,
}
impl From<Secapen> for bool {
    #[inline(always)]
    fn from(variant: Secapen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SECAPEN` reader - Indicates status of SECAP"]
pub type SecapenR = crate::BitReader<Secapen>;
impl SecapenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Secapen {
        match self.bits {
            true => Secapen::En,
            false => Secapen::Dis,
        }
    }
    #[doc = "Enable SEC-AP"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Secapen::En
    }
    #[doc = "Disable SEC-AP"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Secapen::Dis
    }
}
#[doc = "Indicates status of DFTAPEN\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dftapen {
    #[doc = "1: Enable DFT-TAP"]
    En = 1,
    #[doc = "0: Disable DFT-TAP"]
    Dis = 0,
}
impl From<Dftapen> for bool {
    #[inline(always)]
    fn from(variant: Dftapen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DFTAPEN` reader - Indicates status of DFTAPEN"]
pub type DftapenR = crate::BitReader<Dftapen>;
impl DftapenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dftapen {
        match self.bits {
            true => Dftapen::En,
            false => Dftapen::Dis,
        }
    }
    #[doc = "Enable DFT-TAP"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dftapen::En
    }
    #[doc = "Disable DFT-TAP"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dftapen::Dis
    }
}
#[doc = "Indicates status of CFGAPEN\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cfgapen {
    #[doc = "1: Enable CFG-AP"]
    En = 1,
    #[doc = "0: Disable CFG-AP"]
    Dis = 0,
}
impl From<Cfgapen> for bool {
    #[inline(always)]
    fn from(variant: Cfgapen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CFGAPEN` reader - Indicates status of CFGAPEN"]
pub type CfgapenR = crate::BitReader<Cfgapen>;
impl CfgapenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cfgapen {
        match self.bits {
            true => Cfgapen::En,
            false => Cfgapen::Dis,
        }
    }
    #[doc = "Enable CFG-AP"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cfgapen::En
    }
    #[doc = "Disable CFG-AP"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cfgapen::Dis
    }
}
#[doc = "Indicates status of AHBAPEN\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ahbapen {
    #[doc = "1: Enable AHB-AP"]
    En = 1,
    #[doc = "0: Disable AHB-AP"]
    Dis = 0,
}
impl From<Ahbapen> for bool {
    #[inline(always)]
    fn from(variant: Ahbapen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AHBAPEN` reader - Indicates status of AHBAPEN"]
pub type AhbapenR = crate::BitReader<Ahbapen>;
impl AhbapenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ahbapen {
        match self.bits {
            true => Ahbapen::En,
            false => Ahbapen::Dis,
        }
    }
    #[doc = "Enable AHB-AP"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ahbapen::En
    }
    #[doc = "Disable AHB-AP"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ahbapen::Dis
    }
}
#[doc = "Indicates status of DBGDIS.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dbgdis {
    #[doc = "1: Disables debugging capability"]
    Dis = 1,
    #[doc = "0: Enables debugging capability."]
    En = 0,
}
impl From<Dbgdis> for bool {
    #[inline(always)]
    fn from(variant: Dbgdis) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DBGDIS` reader - Indicates status of DBGDIS."]
pub type DbgdisR = crate::BitReader<Dbgdis>;
impl DbgdisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dbgdis {
        match self.bits {
            true => Dbgdis::Dis,
            false => Dbgdis::En,
        }
    }
    #[doc = "Disables debugging capability"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dbgdis::Dis
    }
    #[doc = "Enables debugging capability."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dbgdis::En
    }
}
impl R {
    #[doc = "Bit 0 - Indicates status of SECAP"]
    #[inline(always)]
    pub fn secapen(&self) -> SecapenR {
        SecapenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - Indicates status of DFTAPEN"]
    #[inline(always)]
    pub fn dftapen(&self) -> DftapenR {
        DftapenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Indicates status of CFGAPEN"]
    #[inline(always)]
    pub fn cfgapen(&self) -> CfgapenR {
        CfgapenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Indicates status of AHBAPEN"]
    #[inline(always)]
    pub fn ahbapen(&self) -> AhbapenR {
        AhbapenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Indicates status of DBGDIS."]
    #[inline(always)]
    pub fn dbgdis(&self) -> DbgdisR {
        DbgdisR::new(((self.bits >> 6) & 1) != 0)
    }
}
#[doc = "This register indicates the status of different AP firewalls.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`special_auth::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SpecialAuthSpec;
impl crate::RegisterSpec for SpecialAuthSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`special_auth::R`](R) reader structure"]
impl crate::Readable for SpecialAuthSpec {}
#[doc = "`reset()` method sets SPECIAL_AUTH to value 0x13"]
impl crate::Resettable for SpecialAuthSpec {
    const RESET_VALUE: u32 = 0x13;
}
