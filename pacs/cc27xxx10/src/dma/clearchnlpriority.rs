#[doc = "Register `CLEARCHNLPRIORITY` writer"]
pub type W = crate::W<ClearchnlprioritySpec>;
#[doc = "Field `CHNLS` writer - Clear the appropriate bit to select the default priority level for the specified uDMA channel. Write as: Bit \\[Ch\\] = 0: No effect. Use the SETCHNLPRIORITY.CHNLS to set channel Ch to the high priority level. Bit \\[Ch\\] = 1: Channel Ch uses the default priority level. Writing to a bit where a uDMA channel is not implemented has no effect"]
pub type ChnlsW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl W {
    #[doc = "Bits 0:11 - Clear the appropriate bit to select the default priority level for the specified uDMA channel. Write as: Bit \\[Ch\\] = 0: No effect. Use the SETCHNLPRIORITY.CHNLS to set channel Ch to the high priority level. Bit \\[Ch\\] = 1: Channel Ch uses the default priority level. Writing to a bit where a uDMA channel is not implemented has no effect"]
    #[inline(always)]
    pub fn chnls(&mut self) -> ChnlsW<'_, ClearchnlprioritySpec> {
        ChnlsW::new(self, 0)
    }
}
#[doc = "Clear Channel Priority Register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clearchnlpriority::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClearchnlprioritySpec;
impl crate::RegisterSpec for ClearchnlprioritySpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`clearchnlpriority::W`](W) writer structure"]
impl crate::Writable for ClearchnlprioritySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CLEARCHNLPRIORITY to value 0"]
impl crate::Resettable for ClearchnlprioritySpec {}
