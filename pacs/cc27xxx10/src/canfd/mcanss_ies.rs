#[doc = "Register `MCANSS_IES` reader"]
pub type R = crate::R<McanssIesSpec>;
#[doc = "Field `EXT_TS_CNTR_OVFL` reader - External Timestamp Counter Overflow masked interrupt status. 0 External timestamp counter overflow interrupt is cleared 1 External timestamp counter overflow interrupt is set"]
pub type ExtTsCntrOvflR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - External Timestamp Counter Overflow masked interrupt status. 0 External timestamp counter overflow interrupt is cleared 1 External timestamp counter overflow interrupt is set"]
    #[inline(always)]
    pub fn ext_ts_cntr_ovfl(&self) -> ExtTsCntrOvflR {
        ExtTsCntrOvflR::new((self.bits & 1) != 0)
    }
}
#[doc = "MCAN Subsystem Masked Interrupt Status. It is the logical AND of IRS and IE for the respecitve bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_ies::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanssIesSpec;
impl crate::RegisterSpec for McanssIesSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanss_ies::R`](R) reader structure"]
impl crate::Readable for McanssIesSpec {}
#[doc = "`reset()` method sets MCANSS_IES to value 0"]
impl crate::Resettable for McanssIesSpec {
    const RESET_VALUE: u32 = 0;
}
