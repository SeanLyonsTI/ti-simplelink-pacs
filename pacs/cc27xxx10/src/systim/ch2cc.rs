#[doc = "Register `CH2CC` reader"]
pub type R = crate::R<Ch2ccSpec>;
#[doc = "Register `CH2CC` writer"]
pub type W = crate::W<Ch2ccSpec>;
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
    pub fn val(&mut self) -> ValW<'_, Ch2ccSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "System Timer channel 2 Capture/Compare register. This register when written with any compare value will arm the channel to work in compare mode. Reads to this register will clear the Corresponding RIS.EV2 bit.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch2cc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch2cc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch2ccSpec;
impl crate::RegisterSpec for Ch2ccSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch2cc::R`](R) reader structure"]
impl crate::Readable for Ch2ccSpec {}
#[doc = "`write(|w| ..)` method takes [`ch2cc::W`](W) writer structure"]
impl crate::Writable for Ch2ccSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH2CC to value 0"]
impl crate::Resettable for Ch2ccSpec {}
