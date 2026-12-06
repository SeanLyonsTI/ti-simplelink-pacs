#[doc = "Register `DEMCOHR9_DEMCOHR8` reader"]
pub type R = crate::R<Demcohr9Demcohr8Spec>;
#[doc = "Register `DEMCOHR9_DEMCOHR8` writer"]
pub type W = crate::W<Demcohr9Demcohr8Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr9_demcohr8::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr9_demcohr8::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr9Demcohr8Spec;
impl crate::RegisterSpec for Demcohr9Demcohr8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr9_demcohr8::R`](R) reader structure"]
impl crate::Readable for Demcohr9Demcohr8Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr9_demcohr8::W`](W) writer structure"]
impl crate::Writable for Demcohr9Demcohr8Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR9_DEMCOHR8 to value 0"]
impl crate::Resettable for Demcohr9Demcohr8Spec {}
