#[doc = "Register `DEMPHAC3` reader"]
pub type R = crate::R<Demphac3Spec>;
#[doc = "Register `DEMPHAC3` writer"]
pub type W = crate::W<Demphac3Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac3Spec;
impl crate::RegisterSpec for Demphac3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac3::R`](R) reader structure"]
impl crate::Readable for Demphac3Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac3::W`](W) writer structure"]
impl crate::Writable for Demphac3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC3 to value 0"]
impl crate::Resettable for Demphac3Spec {}
