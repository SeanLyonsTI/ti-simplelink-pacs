#[doc = "Register `TDCRESULT` reader"]
pub type R = crate::R<TdcresultSpec>;
#[doc = "Field `VALUE` reader - Internal. Only to be used through TI provided API."]
pub type ValueR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new(self.bits)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcresult::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcresultSpec;
impl crate::RegisterSpec for TdcresultSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcresult::R`](R) reader structure"]
impl crate::Readable for TdcresultSpec {}
#[doc = "`reset()` method sets TDCRESULT to value 0x02"]
impl crate::Resettable for TdcresultSpec {
    const RESET_VALUE: u32 = 0x02;
}
