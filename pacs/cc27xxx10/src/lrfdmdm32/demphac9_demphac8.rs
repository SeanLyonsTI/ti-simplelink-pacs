#[doc = "Register `DEMPHAC9_DEMPHAC8` reader"]
pub type R = crate::R<Demphac9Demphac8Spec>;
#[doc = "Register `DEMPHAC9_DEMPHAC8` writer"]
pub type W = crate::W<Demphac9Demphac8Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl core::fmt::Debug for crate::generic::Reg<Demphac9Demphac8Spec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(&self.read(), f)
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demphac9_demphac8::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demphac9_demphac8::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac9Demphac8Spec;
impl crate::RegisterSpec for Demphac9Demphac8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac9_demphac8::R`](R) reader structure"]
impl crate::Readable for Demphac9Demphac8Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac9_demphac8::W`](W) writer structure"]
impl crate::Writable for Demphac9Demphac8Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMPHAC9_DEMPHAC8 to value 0"]
impl crate::Resettable for Demphac9Demphac8Spec {
    const RESET_VALUE: u32 = 0;
}
