#[doc = "Register `PIDR6` reader"]
pub type R = crate::R<Pidr6Spec>;
#[doc = "Register `PIDR6` writer"]
pub type W = crate::W<Pidr6Spec>;
impl W {}
#[doc = "Peripheral ID Register 6 Reserved\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pidr6::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pidr6::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pidr6Spec;
impl crate::RegisterSpec for Pidr6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pidr6::R`](R) reader structure"]
impl crate::Readable for Pidr6Spec {}
#[doc = "`write(|w| ..)` method takes [`pidr6::W`](W) writer structure"]
impl crate::Writable for Pidr6Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PIDR6 to value 0"]
impl crate::Resettable for Pidr6Spec {
    const RESET_VALUE: u32 = 0;
}
