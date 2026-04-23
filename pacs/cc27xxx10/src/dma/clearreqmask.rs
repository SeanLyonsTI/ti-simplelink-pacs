#[doc = "Register `CLEARREQMASK` writer"]
pub type W = crate::W<ClearreqmaskSpec>;
#[doc = "Field `CHNLS` writer - Set the appropriate bit to enable uDMA request for the channel. Write as: Bit \\[Ch\\]
= 0: No effect. Use the SETREQMASK.CHNLS to disable channel Ch from generating requests. Bit \\[Ch\\]
= 1: Enables channel \\[Ch\\]
to generate uDMA requests. Writing to a bit where a uDMA channel is not implemented has no effect."]
pub type ChnlsW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl W {
    #[doc = "Bits 0:11 - Set the appropriate bit to enable uDMA request for the channel. Write as: Bit \\[Ch\\]
= 0: No effect. Use the SETREQMASK.CHNLS to disable channel Ch from generating requests. Bit \\[Ch\\]
= 1: Enables channel \\[Ch\\]
to generate uDMA requests. Writing to a bit where a uDMA channel is not implemented has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn chnls(&mut self) -> ChnlsW<ClearreqmaskSpec> {
        ChnlsW::new(self, 0)
    }
}
#[doc = "Clear Channel Request Mask Register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`clearreqmask::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClearreqmaskSpec;
impl crate::RegisterSpec for ClearreqmaskSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`clearreqmask::W`](W) writer structure"]
impl crate::Writable for ClearreqmaskSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CLEARREQMASK to value 0"]
impl crate::Resettable for ClearreqmaskSpec {
    const RESET_VALUE: u32 = 0;
}
