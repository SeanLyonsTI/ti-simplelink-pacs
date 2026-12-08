#[doc = "Register `PIDR5` reader"]
pub type R = crate::R<Pidr5Spec>;
#[doc = "Register `PIDR5` writer"]
pub type W = crate::W<Pidr5Spec>;
impl W {}
#[doc = "Peripheral ID Register 5 Reserved\n\nYou can [`read`](crate::Reg::read) this register and get [`pidr5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pidr5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pidr5Spec;
impl crate::RegisterSpec for Pidr5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pidr5::R`](R) reader structure"]
impl crate::Readable for Pidr5Spec {}
#[doc = "`write(|w| ..)` method takes [`pidr5::W`](W) writer structure"]
impl crate::Writable for Pidr5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PIDR5 to value 0"]
impl crate::Resettable for Pidr5Spec {}
