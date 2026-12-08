#[doc = "Register `DEMDSBU2` reader"]
pub type R = crate::R<Demdsbu2Spec>;
#[doc = "Register `DEMDSBU2` writer"]
pub type W = crate::W<Demdsbu2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demdsbu2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demdsbu2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demdsbu2Spec;
impl crate::RegisterSpec for Demdsbu2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demdsbu2::R`](R) reader structure"]
impl crate::Readable for Demdsbu2Spec {}
#[doc = "`write(|w| ..)` method takes [`demdsbu2::W`](W) writer structure"]
impl crate::Writable for Demdsbu2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMDSBU2 to value 0"]
impl crate::Resettable for Demdsbu2Spec {}
