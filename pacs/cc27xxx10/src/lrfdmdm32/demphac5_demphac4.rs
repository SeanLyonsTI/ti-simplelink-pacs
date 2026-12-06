#[doc = "Register `DEMPHAC5_DEMPHAC4` reader"]
pub type R = crate::R<Demphac5Demphac4Spec>;
#[doc = "Register `DEMPHAC5_DEMPHAC4` writer"]
pub type W = crate::W<Demphac5Demphac4Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac5_demphac4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac5_demphac4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac5Demphac4Spec;
impl crate::RegisterSpec for Demphac5Demphac4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac5_demphac4::R`](R) reader structure"]
impl crate::Readable for Demphac5Demphac4Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac5_demphac4::W`](W) writer structure"]
impl crate::Writable for Demphac5Demphac4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC5_DEMPHAC4 to value 0"]
impl crate::Resettable for Demphac5Demphac4Spec {}
