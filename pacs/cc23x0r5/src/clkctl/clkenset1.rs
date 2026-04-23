#[doc = "Register `CLKENSET1` writer"]
pub type W = crate::W<Clkenset1Spec>;
impl W {}
#[doc = "Clock Enable Set Register 1. This register enables IP clocks in the system. Used to set the corresponding fields in CLKCFG1 to 1.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`clkenset1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Clkenset1Spec;
impl crate::RegisterSpec for Clkenset1Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`clkenset1::W`](W) writer structure"]
impl crate::Writable for Clkenset1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CLKENSET1 to value 0"]
impl crate::Resettable for Clkenset1Spec {
    const RESET_VALUE: u32 = 0;
}
