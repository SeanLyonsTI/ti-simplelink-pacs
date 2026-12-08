#[doc = "Register `DEMPHAC1_DEMPHAC0` reader"]
pub type R = crate::R<Demphac1Demphac0Spec>;
#[doc = "Register `DEMPHAC1_DEMPHAC0` writer"]
pub type W = crate::W<Demphac1Demphac0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac1_demphac0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac1_demphac0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac1Demphac0Spec;
impl crate::RegisterSpec for Demphac1Demphac0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac1_demphac0::R`](R) reader structure"]
impl crate::Readable for Demphac1Demphac0Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac1_demphac0::W`](W) writer structure"]
impl crate::Writable for Demphac1Demphac0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC1_DEMPHAC0 to value 0"]
impl crate::Resettable for Demphac1Demphac0Spec {}
