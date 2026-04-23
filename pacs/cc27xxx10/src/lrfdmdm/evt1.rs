#[doc = "Register `EVT1` reader"]
pub type R = crate::R<Evt1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preambledone {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Preambledone> for bool {
    #[inline(always)]
    fn from(variant: Preambledone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PREAMBLEDONE` reader - Internal. Only to be used through TI provided API."]
pub type PreambledoneR = crate::BitReader<Preambledone>;
impl PreambledoneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Preambledone {
        match self.bits {
            true => Preambledone::One,
            false => Preambledone::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Preambledone::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Preambledone::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clkenbaud {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Clkenbaud> for bool {
    #[inline(always)]
    fn from(variant: Clkenbaud) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLKENBAUD` reader - Internal. Only to be used through TI provided API."]
pub type ClkenbaudR = crate::BitReader<Clkenbaud>;
impl ClkenbaudR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clkenbaud {
        match self.bits {
            true => Clkenbaud::One,
            false => Clkenbaud::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Clkenbaud::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Clkenbaud::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifowready {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Fifowready> for bool {
    #[inline(always)]
    fn from(variant: Fifowready) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFOWREADY` reader - Internal. Only to be used through TI provided API."]
pub type FifowreadyR = crate::BitReader<Fifowready>;
impl FifowreadyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fifowready {
        match self.bits {
            true => Fifowready::One,
            false => Fifowready::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Fifowready::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Fifowready::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fiforvalid {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Fiforvalid> for bool {
    #[inline(always)]
    fn from(variant: Fiforvalid) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFORVALID` reader - Internal. Only to be used through TI provided API."]
pub type FiforvalidR = crate::BitReader<Fiforvalid>;
impl FiforvalidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fiforvalid {
        match self.bits {
            true => Fiforvalid::One,
            false => Fiforvalid::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Fiforvalid::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Fiforvalid::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clkenbaudf {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Clkenbaudf> for bool {
    #[inline(always)]
    fn from(variant: Clkenbaudf) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLKENBAUDF` reader - Internal. Only to be used through TI provided API."]
pub type ClkenbaudfR = crate::BitReader<Clkenbaudf>;
impl ClkenbaudfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clkenbaudf {
        match self.bits {
            true => Clkenbaudf::One,
            false => Clkenbaudf::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Clkenbaudf::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Clkenbaudf::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swqusynced {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Swqusynced> for bool {
    #[inline(always)]
    fn from(variant: Swqusynced) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SWQUSYNCED` reader - Internal. Only to be used through TI provided API."]
pub type SwqusyncedR = crate::BitReader<Swqusynced>;
impl SwqusyncedR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Swqusynced {
        match self.bits {
            true => Swqusynced::One,
            false => Swqusynced::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Swqusynced::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Swqusynced::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swqufalsesync {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Swqufalsesync> for bool {
    #[inline(always)]
    fn from(variant: Swqufalsesync) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SWQUFALSESYNC` reader - Internal. Only to be used through TI provided API."]
pub type SwqufalsesyncR = crate::BitReader<Swqufalsesync>;
impl SwqufalsesyncR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Swqufalsesync {
        match self.bits {
            true => Swqufalsesync::One,
            false => Swqufalsesync::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Swqufalsesync::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Swqufalsesync::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rstop {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<S2rstop> for bool {
    #[inline(always)]
    fn from(variant: S2rstop) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S2RSTOP` reader - Internal. Only to be used through TI provided API."]
pub type S2rstopR = crate::BitReader<S2rstop>;
impl S2rstopR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> S2rstop {
        match self.bits {
            true => S2rstop::One,
            false => S2rstop::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == S2rstop::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == S2rstop::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refclk {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Refclk> for bool {
    #[inline(always)]
    fn from(variant: Refclk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `REFCLK` reader - Internal. Only to be used through TI provided API."]
pub type RefclkR = crate::BitReader<Refclk>;
impl RefclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Refclk {
        match self.bits {
            true => Refclk::One,
            false => Refclk::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Refclk::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Refclk::Zero
    }
}
#[doc = "Field `COHRUPD` reader - Internal. Only to be used through TI provided API."]
pub type CohrupdR = crate::BitReader;
#[doc = "Field `COHRBUF` reader - Internal. Only to be used through TI provided API."]
pub type CohrbufR = crate::BitReader;
#[doc = "Field `COHRFSM` reader - Internal. Only to be used through TI provided API."]
pub type CohrfsmR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn preambledone(&self) -> PreambledoneR {
        PreambledoneR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clkenbaud(&self) -> ClkenbaudR {
        ClkenbaudR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifowready(&self) -> FifowreadyR {
        FifowreadyR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fiforvalid(&self) -> FiforvalidR {
        FiforvalidR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clkenbaudf(&self) -> ClkenbaudfR {
        ClkenbaudfR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swqusynced(&self) -> SwqusyncedR {
        SwqusyncedR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swqufalsesync(&self) -> SwqufalsesyncR {
        SwqufalsesyncR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s2rstop(&self) -> S2rstopR {
        S2rstopR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refclk(&self) -> RefclkR {
        RefclkR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cohrupd(&self) -> CohrupdR {
        CohrupdR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cohrbuf(&self) -> CohrbufR {
        CohrbufR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cohrfsm(&self) -> CohrfsmR {
        CohrfsmR::new(((self.bits >> 11) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evt1Spec;
impl crate::RegisterSpec for Evt1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evt1::R`](R) reader structure"]
impl crate::Readable for Evt1Spec {}
#[doc = "`reset()` method sets EVT1 to value 0"]
impl crate::Resettable for Evt1Spec {
    const RESET_VALUE: u32 = 0;
}
