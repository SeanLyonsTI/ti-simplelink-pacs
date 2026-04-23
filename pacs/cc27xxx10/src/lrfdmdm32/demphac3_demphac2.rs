#[doc = "Register `DEMPHAC3_DEMPHAC2` reader"]
pub type R = crate::R<Demphac3Demphac2Spec>;
#[doc = "Register `DEMPHAC3_DEMPHAC2` writer"]
pub type W = crate::W<Demphac3Demphac2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl core::fmt::Debug for crate::generic::Reg<Demphac3Demphac2Spec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(&self.read(), f)
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac3_demphac2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac3_demphac2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac3Demphac2Spec;
impl crate::RegisterSpec for Demphac3Demphac2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac3_demphac2::R`](R) reader structure"]
impl crate::Readable for Demphac3Demphac2Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac3_demphac2::W`](W) writer structure"]
impl crate::Writable for Demphac3Demphac2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMPHAC3_DEMPHAC2 to value 0"]
impl crate::Resettable for Demphac3Demphac2Spec {
    const RESET_VALUE: u32 = 0;
}
