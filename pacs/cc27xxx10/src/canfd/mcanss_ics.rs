#[doc = "Register `MCANSS_ICS` writer"]
pub type W = crate::W<McanssIcsSpec>;
#[doc = "Field `EXT_TS_CNTR_OVFL` writer - External Timestamp Counter Overflow Interrupt Status Clear. Reads always return a 0. 0 Write of '0' has no effect 1 Write of '1' clears the MCANSS_IRS.EXT_TS_CNTR_OVFL bit"]
pub type ExtTsCntrOvflW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - External Timestamp Counter Overflow Interrupt Status Clear. Reads always return a 0. 0 Write of '0' has no effect 1 Write of '1' clears the MCANSS_IRS.EXT_TS_CNTR_OVFL bit"]
    #[inline(always)]
    pub fn ext_ts_cntr_ovfl(&mut self) -> ExtTsCntrOvflW<'_, McanssIcsSpec> {
        ExtTsCntrOvflW::new(self, 0)
    }
}
#[doc = "MCAN Subsystem Interrupt Clear Shadow Register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcanss_ics::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanssIcsSpec;
impl crate::RegisterSpec for McanssIcsSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`mcanss_ics::W`](W) writer structure"]
impl crate::Writable for McanssIcsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCANSS_ICS to value 0"]
impl crate::Resettable for McanssIcsSpec {}
