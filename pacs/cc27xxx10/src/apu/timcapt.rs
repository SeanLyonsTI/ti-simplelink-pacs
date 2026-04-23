#[doc = "Register `TIMCAPT` reader"]
pub type R = crate::R<TimcaptSpec>;
#[doc = "Field `VALUE` reader - Internal. Only to be used through TI provided API."]
pub type ValueR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timcapt::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimcaptSpec;
impl crate::RegisterSpec for TimcaptSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timcapt::R`](R) reader structure"]
impl crate::Readable for TimcaptSpec {}
#[doc = "`reset()` method sets TIMCAPT to value 0"]
impl crate::Resettable for TimcaptSpec {
    const RESET_VALUE: u32 = 0;
}
