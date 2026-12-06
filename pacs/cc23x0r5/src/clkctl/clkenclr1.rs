#[doc = "Register `CLKENCLR1` writer"]
pub type W = crate::W<Clkenclr1Spec>;
impl W {}
#[doc = "Clock Enable Clear Register 1. This register disables IP clocks in the system. Used to clear the corresponding fields in CLKCFG1 to 0.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clkenclr1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Clkenclr1Spec;
impl crate::RegisterSpec for Clkenclr1Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`clkenclr1::W`](W) writer structure"]
impl crate::Writable for Clkenclr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CLKENCLR1 to value 0"]
impl crate::Resettable for Clkenclr1Spec {}
