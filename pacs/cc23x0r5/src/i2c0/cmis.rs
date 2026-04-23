#[doc = "Register `CMIS` reader"]
pub type R = crate::R<CmisSpec>;
#[doc = "Masked interrupt status This bit is cleared by writing 1 to CICR.IC bit.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mis {
    #[doc = "1: Masked interrupt occured"]
    Set = 1,
    #[doc = "0: Masked interrupt did not occur"]
    Clr = 0,
}
impl From<Mis> for bool {
    #[inline(always)]
    fn from(variant: Mis) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MIS` reader - Masked interrupt status This bit is cleared by writing 1 to CICR.IC bit."]
pub type MisR = crate::BitReader<Mis>;
impl MisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mis {
        match self.bits {
            true => Mis::Set,
            false => Mis::Clr,
        }
    }
    #[doc = "Masked interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Mis::Set
    }
    #[doc = "Masked interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Mis::Clr
    }
}
impl R {
    #[doc = "Bit 0 - Masked interrupt status This bit is cleared by writing 1 to CICR.IC bit."]
    #[inline(always)]
    pub fn mis(&self) -> MisR {
        MisR::new((self.bits & 1) != 0)
    }
}
#[doc = "Controller masked interrupt status This register shows which interrupt is active (based on result from CRIS and CIMR registers).\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmis::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmisSpec;
impl crate::RegisterSpec for CmisSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cmis::R`](R) reader structure"]
impl crate::Readable for CmisSpec {}
#[doc = "`reset()` method sets CMIS to value 0"]
impl crate::Resettable for CmisSpec {
    const RESET_VALUE: u32 = 0;
}
