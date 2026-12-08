#[doc = "Register `DEMCOHR9` reader"]
pub type R = crate::R<Demcohr9Spec>;
#[doc = "Register `DEMCOHR9` writer"]
pub type W = crate::W<Demcohr9Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr9::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr9::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr9Spec;
impl crate::RegisterSpec for Demcohr9Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr9::R`](R) reader structure"]
impl crate::Readable for Demcohr9Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr9::W`](W) writer structure"]
impl crate::Writable for Demcohr9Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR9 to value 0"]
impl crate::Resettable for Demcohr9Spec {}
