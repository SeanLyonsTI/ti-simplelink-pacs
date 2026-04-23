#[doc = "Register `TIMCNT` reader"]
pub type R = crate::R<TimcntSpec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timcnt::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimcntSpec;
impl crate::RegisterSpec for TimcntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timcnt::R`](R) reader structure"]
impl crate::Readable for TimcntSpec {}
#[doc = "`reset()` method sets TIMCNT to value 0"]
impl crate::Resettable for TimcntSpec {
    const RESET_VALUE: u32 = 0;
}
