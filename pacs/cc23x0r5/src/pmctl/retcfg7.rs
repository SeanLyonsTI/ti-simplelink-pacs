#[doc = "Register `RETCFG7` reader"]
pub type R = crate::R<Retcfg7Spec>;
#[doc = "Register `RETCFG7` writer"]
pub type W = crate::W<Retcfg7Spec>;
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`retcfg7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`retcfg7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Retcfg7Spec;
impl crate::RegisterSpec for Retcfg7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`retcfg7::R`](R) reader structure"]
impl crate::Readable for Retcfg7Spec {}
#[doc = "`write(|w| ..)` method takes [`retcfg7::W`](W) writer structure"]
impl crate::Writable for Retcfg7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RETCFG7 to value 0"]
impl crate::Resettable for Retcfg7Spec {}
