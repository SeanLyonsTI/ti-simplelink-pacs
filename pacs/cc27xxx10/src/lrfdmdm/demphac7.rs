#[doc = "Register `DEMPHAC7` reader"]
pub type R = crate::R<Demphac7Spec>;
#[doc = "Register `DEMPHAC7` writer"]
pub type W = crate::W<Demphac7Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac7Spec;
impl crate::RegisterSpec for Demphac7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac7::R`](R) reader structure"]
impl crate::Readable for Demphac7Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac7::W`](W) writer structure"]
impl crate::Writable for Demphac7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC7 to value 0"]
impl crate::Resettable for Demphac7Spec {}
