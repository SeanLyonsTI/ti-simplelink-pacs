#[doc = "Register `DONEMASK` reader"]
pub type R = crate::R<DonemaskSpec>;
#[doc = "Register `DONEMASK` writer"]
pub type W = crate::W<DonemaskSpec>;
#[doc = "Field `CHNLS` reader - Controls the propagation of the uDMA done and active state to the assigned peripheral. Specifically used for software channels. Read as: Bit \\[Ch\\] = 0: uDMA done and active state for channel Ch is not blocked from reaching to the peripherals. Note that the uDMA done state for channel \\[Ch\\] is blocked from contributing to generation of combined uDMA done signal Bit \\[Ch\\] = 1: uDMA done and active state for channel Ch is blocked from reaching to the peripherals. Note that the uDMA done state for channel \\[Ch\\] is not blocked from contributing to generation of combined uDMA done signal Write as: Bit \\[Ch\\] = 0: Allows uDMA done and active state to propagate to the peripherals. Note that this disables uDMA done state for channel \\[Ch\\] from contributing to generation of combined uDMA done signal Bit \\[Ch\\] = 1: Blocks uDMA done and active state to propagate to the peripherals. Note that this enables uDMA done for channel \\[Ch\\] to contribute to generation of combined uDMA done signal."]
pub type ChnlsR = crate::FieldReader<u16>;
#[doc = "Field `CHNLS` writer - Controls the propagation of the uDMA done and active state to the assigned peripheral. Specifically used for software channels. Read as: Bit \\[Ch\\] = 0: uDMA done and active state for channel Ch is not blocked from reaching to the peripherals. Note that the uDMA done state for channel \\[Ch\\] is blocked from contributing to generation of combined uDMA done signal Bit \\[Ch\\] = 1: uDMA done and active state for channel Ch is blocked from reaching to the peripherals. Note that the uDMA done state for channel \\[Ch\\] is not blocked from contributing to generation of combined uDMA done signal Write as: Bit \\[Ch\\] = 0: Allows uDMA done and active state to propagate to the peripherals. Note that this disables uDMA done state for channel \\[Ch\\] from contributing to generation of combined uDMA done signal Bit \\[Ch\\] = 1: Blocks uDMA done and active state to propagate to the peripherals. Note that this enables uDMA done for channel \\[Ch\\] to contribute to generation of combined uDMA done signal."]
pub type ChnlsW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - Controls the propagation of the uDMA done and active state to the assigned peripheral. Specifically used for software channels. Read as: Bit \\[Ch\\] = 0: uDMA done and active state for channel Ch is not blocked from reaching to the peripherals. Note that the uDMA done state for channel \\[Ch\\] is blocked from contributing to generation of combined uDMA done signal Bit \\[Ch\\] = 1: uDMA done and active state for channel Ch is blocked from reaching to the peripherals. Note that the uDMA done state for channel \\[Ch\\] is not blocked from contributing to generation of combined uDMA done signal Write as: Bit \\[Ch\\] = 0: Allows uDMA done and active state to propagate to the peripherals. Note that this disables uDMA done state for channel \\[Ch\\] from contributing to generation of combined uDMA done signal Bit \\[Ch\\] = 1: Blocks uDMA done and active state to propagate to the peripherals. Note that this enables uDMA done for channel \\[Ch\\] to contribute to generation of combined uDMA done signal."]
    #[inline(always)]
    pub fn chnls(&self) -> ChnlsR {
        ChnlsR::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - Controls the propagation of the uDMA done and active state to the assigned peripheral. Specifically used for software channels. Read as: Bit \\[Ch\\] = 0: uDMA done and active state for channel Ch is not blocked from reaching to the peripherals. Note that the uDMA done state for channel \\[Ch\\] is blocked from contributing to generation of combined uDMA done signal Bit \\[Ch\\] = 1: uDMA done and active state for channel Ch is blocked from reaching to the peripherals. Note that the uDMA done state for channel \\[Ch\\] is not blocked from contributing to generation of combined uDMA done signal Write as: Bit \\[Ch\\] = 0: Allows uDMA done and active state to propagate to the peripherals. Note that this disables uDMA done state for channel \\[Ch\\] from contributing to generation of combined uDMA done signal Bit \\[Ch\\] = 1: Blocks uDMA done and active state to propagate to the peripherals. Note that this enables uDMA done for channel \\[Ch\\] to contribute to generation of combined uDMA done signal."]
    #[inline(always)]
    pub fn chnls(&mut self) -> ChnlsW<'_, DonemaskSpec> {
        ChnlsW::new(self, 0)
    }
}
#[doc = "Channel Request Done Mask Register.\n\nYou can [`read`](crate::Reg::read) this register and get [`donemask::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`donemask::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DonemaskSpec;
impl crate::RegisterSpec for DonemaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`donemask::R`](R) reader structure"]
impl crate::Readable for DonemaskSpec {}
#[doc = "`write(|w| ..)` method takes [`donemask::W`](W) writer structure"]
impl crate::Writable for DonemaskSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DONEMASK to value 0"]
impl crate::Resettable for DonemaskSpec {}
