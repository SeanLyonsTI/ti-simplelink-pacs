#[doc = "Register `MCANERR_AGGR_ENABLE_CLR` reader"]
pub type R = crate::R<McanerrAggrEnableClrSpec>;
#[doc = "Register `MCANERR_AGGR_ENABLE_CLR` writer"]
pub type W = crate::W<McanerrAggrEnableClrSpec>;
#[doc = "Field `ENABLE_PARITY_CLR` reader - Write 1 to disable parity errors. Reads return the corresponding enable bit's current value."]
pub type EnableParityClrR = crate::BitReader;
#[doc = "Field `ENABLE_PARITY_CLR` writer - Write 1 to disable parity errors. Reads return the corresponding enable bit's current value."]
pub type EnableParityClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ENABLE_TIMEOUT_CLR` reader - Write 1 to disable timeout errors. Reads return the corresponding enable bit's current value."]
pub type EnableTimeoutClrR = crate::BitReader;
#[doc = "Field `ENABLE_TIMEOUT_CLR` writer - Write 1 to disable timeout errors. Reads return the corresponding enable bit's current value."]
pub type EnableTimeoutClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Write 1 to disable parity errors. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    pub fn enable_parity_clr(&self) -> EnableParityClrR {
        EnableParityClrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 to disable timeout errors. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    pub fn enable_timeout_clr(&self) -> EnableTimeoutClrR {
        EnableTimeoutClrR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Write 1 to disable parity errors. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    #[must_use]
    pub fn enable_parity_clr(&mut self) -> EnableParityClrW<McanerrAggrEnableClrSpec> {
        EnableParityClrW::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to disable timeout errors. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    #[must_use]
    pub fn enable_timeout_clr(&mut self) -> EnableTimeoutClrW<McanerrAggrEnableClrSpec> {
        EnableTimeoutClrW::new(self, 1)
    }
}
#[doc = "MCAN Error Aggregator Enable Clear Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_aggr_enable_clr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_aggr_enable_clr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanerrAggrEnableClrSpec;
impl crate::RegisterSpec for McanerrAggrEnableClrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanerr_aggr_enable_clr::R`](R) reader structure"]
impl crate::Readable for McanerrAggrEnableClrSpec {}
#[doc = "`write(|w| ..)` method takes [`mcanerr_aggr_enable_clr::W`](W) writer structure"]
impl crate::Writable for McanerrAggrEnableClrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCANERR_AGGR_ENABLE_CLR to value 0"]
impl crate::Resettable for McanerrAggrEnableClrSpec {
    const RESET_VALUE: u32 = 0;
}
