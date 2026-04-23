#[doc = "Register `LRFDIN2SEL` reader"]
pub type R = crate::R<Lrfdin2selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 31"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "31: SYSTIM Channel 4 event, event flag is SYSTIM:MIS.EVT4"]
    Systim4 = 31,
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
            31 => Some(Pubid::Systim4),
            _ => None,
        }
    }
    #[doc = "SYSTIM Channel 4 event, event flag is SYSTIM:MIS.EVT4"]
    #[inline(always)]
    pub fn is_systim4(&self) -> bool {
        *self == Pubid::Systim4
    }
}
impl R {
    #[doc = "Bits 0:5 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Output Selection for LRFDIN2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lrfdin2sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Lrfdin2selSpec;
impl crate::RegisterSpec for Lrfdin2selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lrfdin2sel::R`](R) reader structure"]
impl crate::Readable for Lrfdin2selSpec {}
#[doc = "`reset()` method sets LRFDIN2SEL to value 0x1f"]
impl crate::Resettable for Lrfdin2selSpec {
    const RESET_VALUE: u32 = 0x1f;
}
