#[doc = "Register `CH2CCSR` reader"]
pub type R = crate::R<Ch2ccsrSpec>;
#[doc = "Register `CH2CCSR` writer"]
pub type W = crate::W<Ch2ccsrSpec>;
#[doc = "Field `VAL` reader - Capture/compare value"]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Capture/compare value"]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Capture/compare value"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Capture/compare value"]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, Ch2ccsrSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Save/restore alias register for channel 2. A read to this register, will give out the value of register CH2CC. Moreover, reads to this register will not have any effects on RIS.EV2 or configuration of the channel. Write to CH2CCSR sets CH2CC.VAL value of register without affecting channel state or configuration.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch2ccsr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch2ccsr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch2ccsrSpec;
impl crate::RegisterSpec for Ch2ccsrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch2ccsr::R`](R) reader structure"]
impl crate::Readable for Ch2ccsrSpec {}
#[doc = "`write(|w| ..)` method takes [`ch2ccsr::W`](W) writer structure"]
impl crate::Writable for Ch2ccsrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH2CCSR to value 0"]
impl crate::Resettable for Ch2ccsrSpec {}
