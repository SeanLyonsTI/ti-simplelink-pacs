#[doc = "Register `STA` reader"]
pub type R = crate::R<StaSpec>;
#[doc = "Busy. This bit indicates that an active ADC sample or conversion operation is in progress.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    #[doc = "1: ADC sampling or conversion is in progress."]
    Active = 1,
    #[doc = "0: No ADC sampling or conversion in progress."]
    Idle = 0,
}
impl From<Busy> for bool {
    #[inline(always)]
    fn from(variant: Busy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSY` reader - Busy. This bit indicates that an active ADC sample or conversion operation is in progress."]
pub type BusyR = crate::BitReader<Busy>;
impl BusyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Busy {
        match self.bits {
            true => Busy::Active,
            false => Busy::Idle,
        }
    }
    #[doc = "ADC sampling or conversion is in progress."]
    #[inline(always)]
    pub fn is_active(&self) -> bool {
        *self == Busy::Active
    }
    #[doc = "No ADC sampling or conversion in progress."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == Busy::Idle
    }
}
#[doc = "ASC active\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ascact {
    #[doc = "1: ASC active"]
    Active = 1,
    #[doc = "0: Idle or done"]
    Idle = 0,
}
impl From<Ascact> for bool {
    #[inline(always)]
    fn from(variant: Ascact) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ASCACT` reader - ASC active"]
pub type AscactR = crate::BitReader<Ascact>;
impl AscactR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ascact {
        match self.bits {
            true => Ascact::Active,
            false => Ascact::Idle,
        }
    }
    #[doc = "ASC active"]
    #[inline(always)]
    pub fn is_active(&self) -> bool {
        *self == Ascact::Active
    }
    #[doc = "Idle or done"]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == Ascact::Idle
    }
}
impl R {
    #[doc = "Bit 0 - Busy. This bit indicates that an active ADC sample or conversion operation is in progress."]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - ASC active"]
    #[inline(always)]
    pub fn ascact(&self) -> AscactR {
        AscactR::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StaSpec;
impl crate::RegisterSpec for StaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sta::R`](R) reader structure"]
impl crate::Readable for StaSpec {}
#[doc = "`reset()` method sets STA to value 0"]
impl crate::Resettable for StaSpec {
    const RESET_VALUE: u32 = 0;
}
