#[doc = "Register `DEMPHAC9` reader"]
pub type R = crate::R<Demphac9Spec>;
#[doc = "Register `DEMPHAC9` writer"]
pub type W = crate::W<Demphac9Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac9::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac9::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac9Spec;
impl crate::RegisterSpec for Demphac9Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac9::R`](R) reader structure"]
impl crate::Readable for Demphac9Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac9::W`](W) writer structure"]
impl crate::Writable for Demphac9Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC9 to value 0"]
impl crate::Resettable for Demphac9Spec {}
