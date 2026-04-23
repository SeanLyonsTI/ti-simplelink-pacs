#[doc = "Register `HFXTSTAT` reader"]
pub type R = crate::R<HfxtstatSpec>;
#[doc = "Field `GOOD` reader - HFXT clock available. The frequency is not necessarily good enough for radio operation."]
pub type GoodR = crate::BitReader;
#[doc = "Field `FAULT` reader - HFXT clock fault Indicates a lower than expected HFXT frequency. HFXT will not recover from this fault, disabling and re-enabling HFXT is required."]
pub type FaultR = crate::BitReader;
#[doc = "Field `STARTUPTIME` reader - HFXT startup time Can be used by software to plan starting HFXT ahead in time. Measured whenever HFXT is enabled in CLKULL periods (24MHz), from HFXTCTL.EN until the clock is good for radio operation (amplitude compensation is settled)."]
pub type StartuptimeR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bit 0 - HFXT clock available. The frequency is not necessarily good enough for radio operation."]
    #[inline(always)]
    pub fn good(&self) -> GoodR {
        GoodR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - HFXT clock fault Indicates a lower than expected HFXT frequency. HFXT will not recover from this fault, disabling and re-enabling HFXT is required."]
    #[inline(always)]
    pub fn fault(&self) -> FaultR {
        FaultR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 16:30 - HFXT startup time Can be used by software to plan starting HFXT ahead in time. Measured whenever HFXT is enabled in CLKULL periods (24MHz), from HFXTCTL.EN until the clock is good for radio operation (amplitude compensation is settled)."]
    #[inline(always)]
    pub fn startuptime(&self) -> StartuptimeR {
        StartuptimeR::new(((self.bits >> 16) & 0x7fff) as u16)
    }
}
#[doc = "HFXT status information\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxtstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HfxtstatSpec;
impl crate::RegisterSpec for HfxtstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hfxtstat::R`](R) reader structure"]
impl crate::Readable for HfxtstatSpec {}
#[doc = "`reset()` method sets HFXTSTAT to value 0"]
impl crate::Resettable for HfxtstatSpec {
    const RESET_VALUE: u32 = 0;
}
