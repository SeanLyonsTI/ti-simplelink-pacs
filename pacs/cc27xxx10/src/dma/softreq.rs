#[doc = "Register `SOFTREQ` writer"]
pub type W = crate::W<SoftreqSpec>;
#[doc = "Field `CHNLS` writer - Set the appropriate bit to generate a software uDMA request on the corresponding uDMA channel Bit \\[Ch\\] = 0: Does not create a uDMA request for channel Ch Bit \\[Ch\\] = 1: Creates a uDMA request for channel Ch Writing to a bit where a uDMA channel is not implemented does not create a uDMA request for that channel"]
pub type ChnlsW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl W {
    #[doc = "Bits 0:11 - Set the appropriate bit to generate a software uDMA request on the corresponding uDMA channel Bit \\[Ch\\] = 0: Does not create a uDMA request for channel Ch Bit \\[Ch\\] = 1: Creates a uDMA request for channel Ch Writing to a bit where a uDMA channel is not implemented does not create a uDMA request for that channel"]
    #[inline(always)]
    pub fn chnls(&mut self) -> ChnlsW<'_, SoftreqSpec> {
        ChnlsW::new(self, 0)
    }
}
#[doc = "Channel Software Request Register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`softreq::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SoftreqSpec;
impl crate::RegisterSpec for SoftreqSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`softreq::W`](W) writer structure"]
impl crate::Writable for SoftreqSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SOFTREQ to value 0"]
impl crate::Resettable for SoftreqSpec {}
