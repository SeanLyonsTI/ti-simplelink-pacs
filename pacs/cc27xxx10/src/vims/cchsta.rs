#[doc = "Register `CCHSTA` reader"]
pub type R = crate::R<CchstaSpec>;
#[doc = "Enabled. This bit indicate whether cache is enabled or disabled\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum En {
    #[doc = "1: Enabled"]
    En = 1,
    #[doc = "0: Disabled"]
    Dis = 0,
}
impl From<En> for bool {
    #[inline(always)]
    fn from(variant: En) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EN` reader - Enabled. This bit indicate whether cache is enabled or disabled"]
pub type EnR = crate::BitReader<En>;
impl EnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> En {
        match self.bits {
            true => En::En,
            false => En::Dis,
        }
    }
    #[doc = "Enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == En::En
    }
    #[doc = "Disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == En::Dis
    }
}
#[doc = "Busy. This bit indicate Cache is changing state\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    #[doc = "1: Busy"]
    Busy = 1,
    #[doc = "0: Not Busy"]
    Nbusy = 0,
}
impl From<Busy> for bool {
    #[inline(always)]
    fn from(variant: Busy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSY` reader - Busy. This bit indicate Cache is changing state"]
pub type BusyR = crate::BitReader<Busy>;
impl BusyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Busy {
        match self.bits {
            true => Busy::Busy,
            false => Busy::Nbusy,
        }
    }
    #[doc = "Busy"]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == Busy::Busy
    }
    #[doc = "Not Busy"]
    #[inline(always)]
    pub fn is_nbusy(&self) -> bool {
        *self == Busy::Nbusy
    }
}
impl R {
    #[doc = "Bit 0 - Enabled. This bit indicate whether cache is enabled or disabled"]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Busy. This bit indicate Cache is changing state"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "Cache Status. This register gives cache status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cchsta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CchstaSpec;
impl crate::RegisterSpec for CchstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cchsta::R`](R) reader structure"]
impl crate::Readable for CchstaSpec {}
#[doc = "`reset()` method sets CCHSTA to value 0x03"]
impl crate::Resettable for CchstaSpec {
    const RESET_VALUE: u32 = 0x03;
}
