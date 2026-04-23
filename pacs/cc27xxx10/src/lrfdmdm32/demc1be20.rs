#[doc = "Register `DEMC1BE20` reader"]
pub type R = crate::R<Demc1be20Spec>;
#[doc = "Register `DEMC1BE20` writer"]
pub type W = crate::W<Demc1be20Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl core::fmt::Debug for crate::generic::Reg<Demc1be20Spec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(&self.read(), f)
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1be20::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1be20::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be20Spec;
impl crate::RegisterSpec for Demc1be20Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be20::R`](R) reader structure"]
impl crate::Readable for Demc1be20Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1be20::W`](W) writer structure"]
impl crate::Writable for Demc1be20Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMC1BE20 to value 0"]
impl crate::Resettable for Demc1be20Spec {
    const RESET_VALUE: u32 = 0;
}
