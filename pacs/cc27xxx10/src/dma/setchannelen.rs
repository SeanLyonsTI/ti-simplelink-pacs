#[doc = "Register `SETCHANNELEN` reader"]
pub type R = crate::R<SetchannelenSpec>;
#[doc = "Register `SETCHANNELEN` writer"]
pub type W = crate::W<SetchannelenSpec>;
#[doc = "Field `CHNLS` reader - Returns the enable status of the channels, or enable the corresponding channels. Read as: Bit \\[Ch\\] = 0: Channel Ch is disabled. Bit \\[Ch\\] = 1: Channel Ch is enabled. Write as: Bit \\[Ch\\] = 0: No effect. Use the CLEARCHANNELEN.CHNLS to disable a channel Bit \\[Ch\\] = 1: Enables channel Ch Writing to a bit where a uDMA channel is not implemented has no effect"]
pub type ChnlsR = crate::FieldReader<u16>;
#[doc = "Field `CHNLS` writer - Returns the enable status of the channels, or enable the corresponding channels. Read as: Bit \\[Ch\\] = 0: Channel Ch is disabled. Bit \\[Ch\\] = 1: Channel Ch is enabled. Write as: Bit \\[Ch\\] = 0: No effect. Use the CLEARCHANNELEN.CHNLS to disable a channel Bit \\[Ch\\] = 1: Enables channel Ch Writing to a bit where a uDMA channel is not implemented has no effect"]
pub type ChnlsW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - Returns the enable status of the channels, or enable the corresponding channels. Read as: Bit \\[Ch\\] = 0: Channel Ch is disabled. Bit \\[Ch\\] = 1: Channel Ch is enabled. Write as: Bit \\[Ch\\] = 0: No effect. Use the CLEARCHANNELEN.CHNLS to disable a channel Bit \\[Ch\\] = 1: Enables channel Ch Writing to a bit where a uDMA channel is not implemented has no effect"]
    #[inline(always)]
    pub fn chnls(&self) -> ChnlsR {
        ChnlsR::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - Returns the enable status of the channels, or enable the corresponding channels. Read as: Bit \\[Ch\\] = 0: Channel Ch is disabled. Bit \\[Ch\\] = 1: Channel Ch is enabled. Write as: Bit \\[Ch\\] = 0: No effect. Use the CLEARCHANNELEN.CHNLS to disable a channel Bit \\[Ch\\] = 1: Enables channel Ch Writing to a bit where a uDMA channel is not implemented has no effect"]
    #[inline(always)]
    pub fn chnls(&mut self) -> ChnlsW<'_, SetchannelenSpec> {
        ChnlsW::new(self, 0)
    }
}
#[doc = "Set Channel Enable Register.\n\nYou can [`read`](crate::Reg::read) this register and get [`setchannelen::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`setchannelen::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SetchannelenSpec;
impl crate::RegisterSpec for SetchannelenSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`setchannelen::R`](R) reader structure"]
impl crate::Readable for SetchannelenSpec {}
#[doc = "`write(|w| ..)` method takes [`setchannelen::W`](W) writer structure"]
impl crate::Writable for SetchannelenSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SETCHANNELEN to value 0"]
impl crate::Resettable for SetchannelenSpec {}
