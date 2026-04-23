#[doc = "Register `RIS1` reader"]
pub type R = crate::R<Ris1Spec>;
#[doc = "Raw Interrupt status for MCAN Interrupt Line 0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intl0 {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Intl0> for bool {
    #[inline(always)]
    fn from(variant: Intl0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INTL0` reader - Raw Interrupt status for MCAN Interrupt Line 0."]
pub type Intl0R = crate::BitReader<Intl0>;
impl Intl0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Intl0 {
        match self.bits {
            true => Intl0::Set,
            false => Intl0::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Intl0::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Intl0::Clr
    }
}
#[doc = "Raw Interrupt status for MCAN Interrupt Line 1.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intl1 {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Intl1> for bool {
    #[inline(always)]
    fn from(variant: Intl1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INTL1` reader - Raw Interrupt status for MCAN Interrupt Line 1."]
pub type Intl1R = crate::BitReader<Intl1>;
impl Intl1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Intl1 {
        match self.bits {
            true => Intl1::Set,
            false => Intl1::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Intl1::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Intl1::Clr
    }
}
#[doc = "Raw Interrupt status for Message RAM SEC interrupt.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sec {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Sec> for bool {
    #[inline(always)]
    fn from(variant: Sec) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEC` reader - Raw Interrupt status for Message RAM SEC interrupt."]
pub type SecR = crate::BitReader<Sec>;
impl SecR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sec {
        match self.bits {
            true => Sec::Set,
            false => Sec::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Sec::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Sec::Clr
    }
}
#[doc = "Raw Interrupt Status for Message RAM DED interrupt.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ded {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Ded> for bool {
    #[inline(always)]
    fn from(variant: Ded) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DED` reader - Raw Interrupt Status for Message RAM DED interrupt."]
pub type DedR = crate::BitReader<Ded>;
impl DedR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ded {
        match self.bits {
            true => Ded::Set,
            false => Ded::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Ded::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Ded::Clr
    }
}
#[doc = "Raw Interrupt Status for External Timestamp Counter Overflow interrupt.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtTsOrWake {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<ExtTsOrWake> for bool {
    #[inline(always)]
    fn from(variant: ExtTsOrWake) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EXT_TS_OR_WAKE` reader - Raw Interrupt Status for External Timestamp Counter Overflow interrupt."]
pub type ExtTsOrWakeR = crate::BitReader<ExtTsOrWake>;
impl ExtTsOrWakeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ExtTsOrWake {
        match self.bits {
            true => ExtTsOrWake::Set,
            false => ExtTsOrWake::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == ExtTsOrWake::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == ExtTsOrWake::Clr
    }
}
#[doc = "Raw Interrupt Status for Filter Event 2 interrupt.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fe2 {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Fe2> for bool {
    #[inline(always)]
    fn from(variant: Fe2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FE2` reader - Raw Interrupt Status for Filter Event 2 interrupt."]
pub type Fe2R = crate::BitReader<Fe2>;
impl Fe2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fe2 {
        match self.bits {
            true => Fe2::Set,
            false => Fe2::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Fe2::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Fe2::Clr
    }
}
#[doc = "Raw Interrupt Status for DMA Done interrupt of DMA channel0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaDone0 {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<DmaDone0> for bool {
    #[inline(always)]
    fn from(variant: DmaDone0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA_DONE0` reader - Raw Interrupt Status for DMA Done interrupt of DMA channel0."]
pub type DmaDone0R = crate::BitReader<DmaDone0>;
impl DmaDone0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DmaDone0 {
        match self.bits {
            true => DmaDone0::Set,
            false => DmaDone0::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == DmaDone0::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == DmaDone0::Clr
    }
}
#[doc = "Raw Interrupt Status for DMA Done interrupt of DMA channel1.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaDone1 {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<DmaDone1> for bool {
    #[inline(always)]
    fn from(variant: DmaDone1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA_DONE1` reader - Raw Interrupt Status for DMA Done interrupt of DMA channel1."]
pub type DmaDone1R = crate::BitReader<DmaDone1>;
impl DmaDone1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DmaDone1 {
        match self.bits {
            true => DmaDone1::Set,
            false => DmaDone1::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == DmaDone1::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == DmaDone1::Clr
    }
}
impl R {
    #[doc = "Bit 0 - Raw Interrupt status for MCAN Interrupt Line 0."]
    #[inline(always)]
    pub fn intl0(&self) -> Intl0R {
        Intl0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Raw Interrupt status for MCAN Interrupt Line 1."]
    #[inline(always)]
    pub fn intl1(&self) -> Intl1R {
        Intl1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Raw Interrupt status for Message RAM SEC interrupt."]
    #[inline(always)]
    pub fn sec(&self) -> SecR {
        SecR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Raw Interrupt Status for Message RAM DED interrupt."]
    #[inline(always)]
    pub fn ded(&self) -> DedR {
        DedR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Raw Interrupt Status for External Timestamp Counter Overflow interrupt."]
    #[inline(always)]
    pub fn ext_ts_or_wake(&self) -> ExtTsOrWakeR {
        ExtTsOrWakeR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Raw Interrupt Status for Filter Event 2 interrupt."]
    #[inline(always)]
    pub fn fe2(&self) -> Fe2R {
        Fe2R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Raw Interrupt Status for DMA Done interrupt of DMA channel0."]
    #[inline(always)]
    pub fn dma_done0(&self) -> DmaDone0R {
        DmaDone0R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Raw Interrupt Status for DMA Done interrupt of DMA channel1."]
    #[inline(always)]
    pub fn dma_done1(&self) -> DmaDone1R {
        DmaDone1R::new(((self.bits >> 7) & 1) != 0)
    }
}
#[doc = "Raw interrupt status. Reflects all pending interrupts, regardless of masking. The RIS0 register allows the user to implement a poll scheme. A flag set in this register can be cleared by writing 1 to the ICLR register bit even if the corresponding IMASK bit is not enabled.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ris1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ris1Spec;
impl crate::RegisterSpec for Ris1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ris1::R`](R) reader structure"]
impl crate::Readable for Ris1Spec {}
#[doc = "`reset()` method sets RIS1 to value 0"]
impl crate::Resettable for Ris1Spec {
    const RESET_VALUE: u32 = 0;
}
