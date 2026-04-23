#[doc = "Register `CH5CCSR` reader"]
pub type R = crate::R<Ch5ccsrSpec>;
#[doc = "Register `CH5CCSR` writer"]
pub type W = crate::W<Ch5ccsrSpec>;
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
    #[must_use]
    pub fn val(&mut self) -> ValW<Ch5ccsrSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Save/restore alias register for channel 5. A read to this register, will give out the value of register CH5CC. Moreover, reads to this register will not have any effects on RIS.EV5 or configuration of the channel. Write to CH5CCSR sets CH5CC.VAL value of register without affecting channel state or configuration.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch5ccsr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch5ccsr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch5ccsrSpec;
impl crate::RegisterSpec for Ch5ccsrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch5ccsr::R`](R) reader structure"]
impl crate::Readable for Ch5ccsrSpec {}
#[doc = "`write(|w| ..)` method takes [`ch5ccsr::W`](W) writer structure"]
impl crate::Writable for Ch5ccsrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CH5CCSR to value 0"]
impl crate::Resettable for Ch5ccsrSpec {
    const RESET_VALUE: u32 = 0;
}
