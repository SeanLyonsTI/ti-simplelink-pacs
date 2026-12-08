#[doc = "Register `DEMD2XB0` reader"]
pub type R = crate::R<Demd2xb0Spec>;
#[doc = "Register `DEMD2XB0` writer"]
pub type W = crate::W<Demd2xb0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demd2xb0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demd2xb0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demd2xb0Spec;
impl crate::RegisterSpec for Demd2xb0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demd2xb0::R`](R) reader structure"]
impl crate::Readable for Demd2xb0Spec {}
#[doc = "`write(|w| ..)` method takes [`demd2xb0::W`](W) writer structure"]
impl crate::Writable for Demd2xb0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMD2XB0 to value 0"]
impl crate::Resettable for Demd2xb0Spec {}
