#[doc = "Register `STMPINTRIG` reader"]
pub type R = crate::R<StmpintrigSpec>;
#[doc = "Register `STMPINTRIG` writer"]
pub type W = crate::W<StmpintrigSpec>;
#[doc = "Field `INSTARTWCNT` reader - This field configures the compare value used to start the incoming audio streams. This bit field shall equal the WCLK counter value during the WCLK period in which the first input word(s) are sampled and stored to memory (that is the sample at the start of the very first DMA input buffer). The value of this register takes effect when the following conditions are met: - One or more pins are configured as inputs in DIRCFG. - DMACFG has been configured for the correct buffer size, and at least 32 BCLK cycle ticks have happened. Note: To avoid false triggers, this bit field should be set higher than STMPWPER.VALUE."]
pub type InstartwcntR = crate::FieldReader<u16>;
#[doc = "Field `INSTARTWCNT` writer - This field configures the compare value used to start the incoming audio streams. This bit field shall equal the WCLK counter value during the WCLK period in which the first input word(s) are sampled and stored to memory (that is the sample at the start of the very first DMA input buffer). The value of this register takes effect when the following conditions are met: - One or more pins are configured as inputs in DIRCFG. - DMACFG has been configured for the correct buffer size, and at least 32 BCLK cycle ticks have happened. Note: To avoid false triggers, this bit field should be set higher than STMPWPER.VALUE."]
pub type InstartwcntW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - This field configures the compare value used to start the incoming audio streams. This bit field shall equal the WCLK counter value during the WCLK period in which the first input word(s) are sampled and stored to memory (that is the sample at the start of the very first DMA input buffer). The value of this register takes effect when the following conditions are met: - One or more pins are configured as inputs in DIRCFG. - DMACFG has been configured for the correct buffer size, and at least 32 BCLK cycle ticks have happened. Note: To avoid false triggers, this bit field should be set higher than STMPWPER.VALUE."]
    #[inline(always)]
    pub fn instartwcnt(&self) -> InstartwcntR {
        InstartwcntR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - This field configures the compare value used to start the incoming audio streams. This bit field shall equal the WCLK counter value during the WCLK period in which the first input word(s) are sampled and stored to memory (that is the sample at the start of the very first DMA input buffer). The value of this register takes effect when the following conditions are met: - One or more pins are configured as inputs in DIRCFG. - DMACFG has been configured for the correct buffer size, and at least 32 BCLK cycle ticks have happened. Note: To avoid false triggers, this bit field should be set higher than STMPWPER.VALUE."]
    #[inline(always)]
    pub fn instartwcnt(&mut self) -> InstartwcntW<'_, StmpintrigSpec> {
        InstartwcntW::new(self, 0)
    }
}
#[doc = "This register configures WCLK counter trigger value for input pins\n\nYou can [`read`](crate::Reg::read) this register and get [`stmpintrig::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stmpintrig::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StmpintrigSpec;
impl crate::RegisterSpec for StmpintrigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stmpintrig::R`](R) reader structure"]
impl crate::Readable for StmpintrigSpec {}
#[doc = "`write(|w| ..)` method takes [`stmpintrig::W`](W) writer structure"]
impl crate::Writable for StmpintrigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STMPINTRIG to value 0"]
impl crate::Resettable for StmpintrigSpec {}
