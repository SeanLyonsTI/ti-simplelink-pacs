#[doc = "Register `CRIS` reader"]
pub type R = crate::R<CrisSpec>;
#[doc = "Raw interrupt status This bit is cleared by writing 1 to CICR.IC bit.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ris {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Ris> for bool {
    #[inline(always)]
    fn from(variant: Ris) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RIS` reader - Raw interrupt status This bit is cleared by writing 1 to CICR.IC bit."]
pub type RisR = crate::BitReader<Ris>;
impl RisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ris {
        match self.bits {
            true => Ris::Set,
            false => Ris::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Ris::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Ris::Clr
    }
}
impl R {
    #[doc = "Bit 0 - Raw interrupt status This bit is cleared by writing 1 to CICR.IC bit."]
    #[inline(always)]
    pub fn ris(&self) -> RisR {
        RisR::new((self.bits & 1) != 0)
    }
}
#[doc = "Controller raw interrupt status This register shows the unmasked interrupt status.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cris::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CrisSpec;
impl crate::RegisterSpec for CrisSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cris::R`](R) reader structure"]
impl crate::Readable for CrisSpec {}
#[doc = "`reset()` method sets CRIS to value 0"]
impl crate::Resettable for CrisSpec {
    const RESET_VALUE: u32 = 0;
}
