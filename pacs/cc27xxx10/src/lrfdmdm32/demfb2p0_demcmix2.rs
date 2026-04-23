#[doc = "Register `DEMFB2P0_DEMCMIX2` reader"]
pub type R = crate::R<Demfb2p0Demcmix2Spec>;
#[doc = "Register `DEMFB2P0_DEMCMIX2` writer"]
pub type W = crate::W<Demfb2p0Demcmix2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl core::fmt::Debug for crate::generic::Reg<Demfb2p0Demcmix2Spec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(&self.read(), f)
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfb2p0_demcmix2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfb2p0_demcmix2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfb2p0Demcmix2Spec;
impl crate::RegisterSpec for Demfb2p0Demcmix2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfb2p0_demcmix2::R`](R) reader structure"]
impl crate::Readable for Demfb2p0Demcmix2Spec {}
#[doc = "`write(|w| ..)` method takes [`demfb2p0_demcmix2::W`](W) writer structure"]
impl crate::Writable for Demfb2p0Demcmix2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMFB2P0_DEMCMIX2 to value 0"]
impl crate::Resettable for Demfb2p0Demcmix2Spec {
    const RESET_VALUE: u32 = 0;
}
