#[doc = "Register `CNTHIT` reader"]
pub type R = crate::R<CnthitSpec>;
#[doc = "Field `VAL` reader - Hit Counter Value. This counter is cleared by writing CCHCTL.CNTCLR"]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Hit Counter Value. This counter is cleared by writing CCHCTL.CNTCLR"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "Cache Hit Counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cnthit::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CnthitSpec;
impl crate::RegisterSpec for CnthitSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cnthit::R`](R) reader structure"]
impl crate::Readable for CnthitSpec {}
#[doc = "`reset()` method sets CNTHIT to value 0"]
impl crate::Resettable for CnthitSpec {
    const RESET_VALUE: u32 = 0;
}
