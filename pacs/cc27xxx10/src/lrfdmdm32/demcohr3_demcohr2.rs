#[doc = "Register `DEMCOHR3_DEMCOHR2` reader"]
pub type R = crate::R<Demcohr3Demcohr2Spec>;
#[doc = "Register `DEMCOHR3_DEMCOHR2` writer"]
pub type W = crate::W<Demcohr3Demcohr2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr3_demcohr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr3_demcohr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr3Demcohr2Spec;
impl crate::RegisterSpec for Demcohr3Demcohr2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr3_demcohr2::R`](R) reader structure"]
impl crate::Readable for Demcohr3Demcohr2Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr3_demcohr2::W`](W) writer structure"]
impl crate::Writable for Demcohr3Demcohr2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR3_DEMCOHR2 to value 0"]
impl crate::Resettable for Demcohr3Demcohr2Spec {}
