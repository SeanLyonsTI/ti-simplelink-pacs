#[doc = "Register `DEMD2XB0` reader"]
pub type R = crate::R<Demd2xb0Spec>;
#[doc = "Register `DEMD2XB0` writer"]
pub type W = crate::W<Demd2xb0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl core::fmt::Debug for crate::generic::Reg<Demd2xb0Spec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(&self.read(), f)
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demd2xb0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demd2xb0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demd2xb0Spec;
impl crate::RegisterSpec for Demd2xb0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demd2xb0::R`](R) reader structure"]
impl crate::Readable for Demd2xb0Spec {}
#[doc = "`write(|w| ..)` method takes [`demd2xb0::W`](W) writer structure"]
impl crate::Writable for Demd2xb0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMD2XB0 to value 0"]
impl crate::Resettable for Demd2xb0Spec {
    const RESET_VALUE: u32 = 0;
}
