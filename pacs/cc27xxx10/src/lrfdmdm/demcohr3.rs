#[doc = "Register `DEMCOHR3` reader"]
pub type R = crate::R<Demcohr3Spec>;
#[doc = "Register `DEMCOHR3` writer"]
pub type W = crate::W<Demcohr3Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr3Spec;
impl crate::RegisterSpec for Demcohr3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr3::R`](R) reader structure"]
impl crate::Readable for Demcohr3Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr3::W`](W) writer structure"]
impl crate::Writable for Demcohr3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR3 to value 0"]
impl crate::Resettable for Demcohr3Spec {}
