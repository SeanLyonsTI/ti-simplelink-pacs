#[doc = "Register `MCANERR_AGGR_ENABLE_SET` reader"]
pub type R = crate::R<McanerrAggrEnableSetSpec>;
#[doc = "Register `MCANERR_AGGR_ENABLE_SET` writer"]
pub type W = crate::W<McanerrAggrEnableSetSpec>;
#[doc = "Field `ENABLE_PARITY_SET` reader - Write 1 to enable parity errors. Reads return the corresponding enable bit's current value."]
pub type EnableParitySetR = crate::BitReader;
#[doc = "Field `ENABLE_PARITY_SET` writer - Write 1 to enable parity errors. Reads return the corresponding enable bit's current value."]
pub type EnableParitySetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ENABLE_TIMEOUT_SET` reader - Write 1 to enable timeout errors. Reads return the corresponding enable bit's current value."]
pub type EnableTimeoutSetR = crate::BitReader;
#[doc = "Field `ENABLE_TIMEOUT_SET` writer - Write 1 to enable timeout errors. Reads return the corresponding enable bit's current value."]
pub type EnableTimeoutSetW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Write 1 to enable parity errors. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    pub fn enable_parity_set(&self) -> EnableParitySetR {
        EnableParitySetR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 to enable timeout errors. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    pub fn enable_timeout_set(&self) -> EnableTimeoutSetR {
        EnableTimeoutSetR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Write 1 to enable parity errors. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    pub fn enable_parity_set(&mut self) -> EnableParitySetW<'_, McanerrAggrEnableSetSpec> {
        EnableParitySetW::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to enable timeout errors. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    pub fn enable_timeout_set(&mut self) -> EnableTimeoutSetW<'_, McanerrAggrEnableSetSpec> {
        EnableTimeoutSetW::new(self, 1)
    }
}
#[doc = "MCAN Error Aggregator Enable Set Register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcanerr_aggr_enable_set::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcanerr_aggr_enable_set::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanerrAggrEnableSetSpec;
impl crate::RegisterSpec for McanerrAggrEnableSetSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanerr_aggr_enable_set::R`](R) reader structure"]
impl crate::Readable for McanerrAggrEnableSetSpec {}
#[doc = "`write(|w| ..)` method takes [`mcanerr_aggr_enable_set::W`](W) writer structure"]
impl crate::Writable for McanerrAggrEnableSetSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCANERR_AGGR_ENABLE_SET to value 0"]
impl crate::Resettable for McanerrAggrEnableSetSpec {}
