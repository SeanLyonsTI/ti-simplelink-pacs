#[doc = "Register `LRFDIN1SEL` reader"]
pub type R = crate::R<Lrfdin1selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 30"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "30: SYSTIM Channel 3 event, event flag is SYSTIM:MIS.EVT3"]
    Systim3 = 30,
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
            30 => Some(Pubid::Systim3),
            _ => None,
        }
    }
    #[doc = "SYSTIM Channel 3 event, event flag is SYSTIM:MIS.EVT3"]
    #[inline(always)]
    pub fn is_systim3(&self) -> bool {
        *self == Pubid::Systim3
    }
}
impl R {
    #[doc = "Bits 0:5 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Output Selection for LRFDIN1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lrfdin1sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Lrfdin1selSpec;
impl crate::RegisterSpec for Lrfdin1selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lrfdin1sel::R`](R) reader structure"]
impl crate::Readable for Lrfdin1selSpec {}
#[doc = "`reset()` method sets LRFDIN1SEL to value 0x1e"]
impl crate::Resettable for Lrfdin1selSpec {
    const RESET_VALUE: u32 = 0x1e;
}
