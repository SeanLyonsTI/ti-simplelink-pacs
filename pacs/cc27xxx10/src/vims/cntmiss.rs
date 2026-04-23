#[doc = "Register `CNTMISS` reader"]
pub type R = crate::R<CntmissSpec>;
#[doc = "Field `VAL` reader - Miss Counter Value. This counter is cleared by writing CCHCTL.CNTCLR"]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Miss Counter Value. This counter is cleared by writing CCHCTL.CNTCLR"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "Cache Miss Counter\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cntmiss::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CntmissSpec;
impl crate::RegisterSpec for CntmissSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cntmiss::R`](R) reader structure"]
impl crate::Readable for CntmissSpec {}
#[doc = "`reset()` method sets CNTMISS to value 0"]
impl crate::Resettable for CntmissSpec {
    const RESET_VALUE: u32 = 0;
}
