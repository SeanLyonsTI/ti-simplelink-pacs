#[doc = "Register `DEMFB2P2_DEMFB2P1` reader"]
pub type R = crate::R<Demfb2p2Demfb2p1Spec>;
#[doc = "Register `DEMFB2P2_DEMFB2P1` writer"]
pub type W = crate::W<Demfb2p2Demfb2p1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demfb2p2_demfb2p1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demfb2p2_demfb2p1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfb2p2Demfb2p1Spec;
impl crate::RegisterSpec for Demfb2p2Demfb2p1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfb2p2_demfb2p1::R`](R) reader structure"]
impl crate::Readable for Demfb2p2Demfb2p1Spec {}
#[doc = "`write(|w| ..)` method takes [`demfb2p2_demfb2p1::W`](W) writer structure"]
impl crate::Writable for Demfb2p2Demfb2p1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMFB2P2_DEMFB2P1 to value 0"]
impl crate::Resettable for Demfb2p2Demfb2p1Spec {}
