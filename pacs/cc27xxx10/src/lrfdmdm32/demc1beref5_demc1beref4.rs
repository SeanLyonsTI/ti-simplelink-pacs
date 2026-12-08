#[doc = "Register `DEMC1BEREF5_DEMC1BEREF4` reader"]
pub type R = crate::R<Demc1beref5Demc1beref4Spec>;
#[doc = "Register `DEMC1BEREF5_DEMC1BEREF4` writer"]
pub type W = crate::W<Demc1beref5Demc1beref4Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1beref5_demc1beref4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demc1beref5_demc1beref4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1beref5Demc1beref4Spec;
impl crate::RegisterSpec for Demc1beref5Demc1beref4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1beref5_demc1beref4::R`](R) reader structure"]
impl crate::Readable for Demc1beref5Demc1beref4Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1beref5_demc1beref4::W`](W) writer structure"]
impl crate::Writable for Demc1beref5Demc1beref4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMC1BEREF5_DEMC1BEREF4 to value 0"]
impl crate::Resettable for Demc1beref5Demc1beref4Spec {}
