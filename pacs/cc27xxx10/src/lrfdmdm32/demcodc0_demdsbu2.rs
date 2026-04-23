#[doc = "Register `DEMCODC0_DEMDSBU2` reader"]
pub type R = crate::R<Demcodc0Demdsbu2Spec>;
#[doc = "Register `DEMCODC0_DEMDSBU2` writer"]
pub type W = crate::W<Demcodc0Demdsbu2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl core::fmt::Debug for crate::generic::Reg<Demcodc0Demdsbu2Spec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(&self.read(), f)
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcodc0_demdsbu2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcodc0_demdsbu2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcodc0Demdsbu2Spec;
impl crate::RegisterSpec for Demcodc0Demdsbu2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcodc0_demdsbu2::R`](R) reader structure"]
impl crate::Readable for Demcodc0Demdsbu2Spec {}
#[doc = "`write(|w| ..)` method takes [`demcodc0_demdsbu2::W`](W) writer structure"]
impl crate::Writable for Demcodc0Demdsbu2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMCODC0_DEMDSBU2 to value 0"]
impl crate::Resettable for Demcodc0Demdsbu2Spec {
    const RESET_VALUE: u32 = 0;
}
