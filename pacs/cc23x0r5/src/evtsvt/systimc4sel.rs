#[doc = "Register `SYSTIMC4SEL` reader"]
pub type R = crate::R<Systimc4selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 44"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "44: LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC2"]
    LrfdEvt2 = 44,
}
impl From<Pubid> for u8 {
    #[inline(always)]
    fn from(variant: Pubid) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pubid {
    type Ux = u8;
}
impl crate::IsEnum for Pubid {}
#[doc = "Field `PUBID` reader - Read only selection value"]
pub type PubidR = crate::FieldReader<Pubid>;
impl PubidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pubid> {
        match self.bits {
            44 => Some(Pubid::LrfdEvt2),
            _ => None,
        }
    }
    #[doc = "LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC2"]
    #[inline(always)]
    pub fn is_lrfd_evt2(&self) -> bool {
        *self == Pubid::LrfdEvt2
    }
}
impl R {
    #[doc = "Bits 0:5 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Output Selection for SYSTIMC4\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systimc4sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Systimc4selSpec;
impl crate::RegisterSpec for Systimc4selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`systimc4sel::R`](R) reader structure"]
impl crate::Readable for Systimc4selSpec {}
#[doc = "`reset()` method sets SYSTIMC4SEL to value 0x2c"]
impl crate::Resettable for Systimc4selSpec {
    const RESET_VALUE: u32 = 0x2c;
}
