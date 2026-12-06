#[doc = "Register `DEMPHAC3_DEMPHAC2` reader"]
pub type R = crate::R<Demphac3Demphac2Spec>;
#[doc = "Register `DEMPHAC3_DEMPHAC2` writer"]
pub type W = crate::W<Demphac3Demphac2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac3_demphac2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac3_demphac2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac3Demphac2Spec;
impl crate::RegisterSpec for Demphac3Demphac2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac3_demphac2::R`](R) reader structure"]
impl crate::Readable for Demphac3Demphac2Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac3_demphac2::W`](W) writer structure"]
impl crate::Writable for Demphac3Demphac2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC3_DEMPHAC2 to value 0"]
impl crate::Resettable for Demphac3Demphac2Spec {}
