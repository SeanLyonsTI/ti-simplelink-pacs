#[doc = "Register `SYSTIMC3SEL` reader"]
pub type R = crate::R<Systimc3selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 51"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "51: LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC1"]
    LrfdEvt1 = 51,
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
            51 => Some(Pubid::LrfdEvt1),
            _ => None,
        }
    }
    #[doc = "LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC1"]
    #[inline(always)]
    pub fn is_lrfd_evt1(&self) -> bool {
        *self == Pubid::LrfdEvt1
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for SYSTIMC3\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systimc3sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Systimc3selSpec;
impl crate::RegisterSpec for Systimc3selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`systimc3sel::R`](R) reader structure"]
impl crate::Readable for Systimc3selSpec {}
#[doc = "`reset()` method sets SYSTIMC3SEL to value 0x33"]
impl crate::Resettable for Systimc3selSpec {
    const RESET_VALUE: u32 = 0x33;
}
