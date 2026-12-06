#[doc = "Register `RETCFG5` reader"]
pub type R = crate::R<Retcfg5Spec>;
#[doc = "Register `RETCFG5` writer"]
pub type W = crate::W<Retcfg5Spec>;
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`retcfg5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`retcfg5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Retcfg5Spec;
impl crate::RegisterSpec for Retcfg5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`retcfg5::R`](R) reader structure"]
impl crate::Readable for Retcfg5Spec {}
#[doc = "`write(|w| ..)` method takes [`retcfg5::W`](W) writer structure"]
impl crate::Writable for Retcfg5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RETCFG5 to value 0"]
impl crate::Resettable for Retcfg5Spec {}
