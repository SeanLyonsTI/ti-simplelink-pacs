#[doc = "Register `PIDR6` reader"]
pub type R = crate::R<Pidr6Spec>;
#[doc = "Register `PIDR6` writer"]
pub type W = crate::W<Pidr6Spec>;
impl W {}
#[doc = "Peripheral ID Register 6 Reserved\n\nYou can [`read`](crate::Reg::read) this register and get [`pidr6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pidr6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pidr6Spec;
impl crate::RegisterSpec for Pidr6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pidr6::R`](R) reader structure"]
impl crate::Readable for Pidr6Spec {}
#[doc = "`write(|w| ..)` method takes [`pidr6::W`](W) writer structure"]
impl crate::Writable for Pidr6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PIDR6 to value 0"]
impl crate::Resettable for Pidr6Spec {}
