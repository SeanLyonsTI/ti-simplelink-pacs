#[doc = "Register `RETCFG3` reader"]
pub type R = crate::R<Retcfg3Spec>;
#[doc = "Register `RETCFG3` writer"]
pub type W = crate::W<Retcfg3Spec>;
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`retcfg3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`retcfg3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Retcfg3Spec;
impl crate::RegisterSpec for Retcfg3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`retcfg3::R`](R) reader structure"]
impl crate::Readable for Retcfg3Spec {}
#[doc = "`write(|w| ..)` method takes [`retcfg3::W`](W) writer structure"]
impl crate::Writable for Retcfg3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RETCFG3 to value 0"]
impl crate::Resettable for Retcfg3Spec {}
