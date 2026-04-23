#[doc = "Register `LRFDIN0SEL` reader"]
pub type R = crate::R<Lrfdin0selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 29"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "29: SYSTIM Channel 2 event, event flag is SYSTIM:MIS.EVT2"]
    Systim2 = 29,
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
            29 => Some(Pubid::Systim2),
            _ => None,
        }
    }
    #[doc = "SYSTIM Channel 2 event, event flag is SYSTIM:MIS.EVT2"]
    #[inline(always)]
    pub fn is_systim2(&self) -> bool {
        *self == Pubid::Systim2
    }
}
impl R {
    #[doc = "Bits 0:5 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Output Selection for LRFDIN0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lrfdin0sel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Lrfdin0selSpec;
impl crate::RegisterSpec for Lrfdin0selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lrfdin0sel::R`](R) reader structure"]
impl crate::Readable for Lrfdin0selSpec {}
#[doc = "`reset()` method sets LRFDIN0SEL to value 0x1d"]
impl crate::Resettable for Lrfdin0selSpec {
    const RESET_VALUE: u32 = 0x1d;
}
