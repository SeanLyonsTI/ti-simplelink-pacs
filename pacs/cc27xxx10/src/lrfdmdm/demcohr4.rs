#[doc = "Register `DEMCOHR4` reader"]
pub type R = crate::R<Demcohr4Spec>;
#[doc = "Register `DEMCOHR4` writer"]
pub type W = crate::W<Demcohr4Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr4Spec;
impl crate::RegisterSpec for Demcohr4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr4::R`](R) reader structure"]
impl crate::Readable for Demcohr4Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr4::W`](W) writer structure"]
impl crate::Writable for Demcohr4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR4 to value 0"]
impl crate::Resettable for Demcohr4Spec {}
