#[doc = "Register `MCANERR_ERR_STAT2` reader"]
pub type R = crate::R<McanerrErrStat2Spec>;
#[doc = "Field `ECC_ROW` reader - Indicates the row address where the single or double-bit error occurred. This value is address offset/4."]
pub type EccRowR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Indicates the row address where the single or double-bit error occurred. This value is address offset/4."]
    #[inline(always)]
    pub fn ecc_row(&self) -> EccRowR {
        EccRowR::new(self.bits)
    }
}
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_err_stat2::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanerrErrStat2Spec;
impl crate::RegisterSpec for McanerrErrStat2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanerr_err_stat2::R`](R) reader structure"]
impl crate::Readable for McanerrErrStat2Spec {}
#[doc = "`reset()` method sets MCANERR_ERR_STAT2 to value 0"]
impl crate::Resettable for McanerrErrStat2Spec {
    const RESET_VALUE: u32 = 0;
}
