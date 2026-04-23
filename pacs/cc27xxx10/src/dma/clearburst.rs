#[doc = "Register `CLEARBURST` writer"]
pub type W = crate::W<ClearburstSpec>;
#[doc = "Field `CHNLS` writer - Set the appropriate bit to enable single transfer requests. Write as: Bit \\[Ch\\]
= 0: No effect. Use the SETBURST.CHNLS to disable single transfer requests. Bit \\[Ch\\]
= 1: Enables single transfer requests on channel Ch. Writing to a bit where a uDMA channel is not implemented has no effect."]
pub type ChnlsW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl W {
    #[doc = "Bits 0:11 - Set the appropriate bit to enable single transfer requests. Write as: Bit \\[Ch\\]
= 0: No effect. Use the SETBURST.CHNLS to disable single transfer requests. Bit \\[Ch\\]
= 1: Enables single transfer requests on channel Ch. Writing to a bit where a uDMA channel is not implemented has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn chnls(&mut self) -> ChnlsW<ClearburstSpec> {
        ChnlsW::new(self, 0)
    }
}
#[doc = "Channel Clear UseBurst Register.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`clearburst::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClearburstSpec;
impl crate::RegisterSpec for ClearburstSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`clearburst::W`](W) writer structure"]
impl crate::Writable for ClearburstSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CLEARBURST to value 0"]
impl crate::Resettable for ClearburstSpec {
    const RESET_VALUE: u32 = 0;
}
