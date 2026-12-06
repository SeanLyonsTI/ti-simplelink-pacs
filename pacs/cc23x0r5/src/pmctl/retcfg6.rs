#[doc = "Register `RETCFG6` reader"]
pub type R = crate::R<Retcfg6Spec>;
#[doc = "Register `RETCFG6` writer"]
pub type W = crate::W<Retcfg6Spec>;
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`retcfg6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`retcfg6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Retcfg6Spec;
impl crate::RegisterSpec for Retcfg6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`retcfg6::R`](R) reader structure"]
impl crate::Readable for Retcfg6Spec {}
#[doc = "`write(|w| ..)` method takes [`retcfg6::W`](W) writer structure"]
impl crate::Writable for Retcfg6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RETCFG6 to value 0"]
impl crate::Resettable for Retcfg6Spec {}
