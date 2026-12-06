#[doc = "Register `DEMFB2P0_DEMCMIX2` reader"]
pub type R = crate::R<Demfb2p0Demcmix2Spec>;
#[doc = "Register `DEMFB2P0_DEMCMIX2` writer"]
pub type W = crate::W<Demfb2p0Demcmix2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demfb2p0_demcmix2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demfb2p0_demcmix2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfb2p0Demcmix2Spec;
impl crate::RegisterSpec for Demfb2p0Demcmix2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfb2p0_demcmix2::R`](R) reader structure"]
impl crate::Readable for Demfb2p0Demcmix2Spec {}
#[doc = "`write(|w| ..)` method takes [`demfb2p0_demcmix2::W`](W) writer structure"]
impl crate::Writable for Demfb2p0Demcmix2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMFB2P0_DEMCMIX2 to value 0"]
impl crate::Resettable for Demfb2p0Demcmix2Spec {}
