#[doc = "Register `DEMDSBU3_DEMDSBU1` reader"]
pub type R = crate::R<Demdsbu3Demdsbu1Spec>;
#[doc = "Register `DEMDSBU3_DEMDSBU1` writer"]
pub type W = crate::W<Demdsbu3Demdsbu1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demdsbu3_demdsbu1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demdsbu3_demdsbu1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demdsbu3Demdsbu1Spec;
impl crate::RegisterSpec for Demdsbu3Demdsbu1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demdsbu3_demdsbu1::R`](R) reader structure"]
impl crate::Readable for Demdsbu3Demdsbu1Spec {}
#[doc = "`write(|w| ..)` method takes [`demdsbu3_demdsbu1::W`](W) writer structure"]
impl crate::Writable for Demdsbu3Demdsbu1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMDSBU3_DEMDSBU1 to value 0"]
impl crate::Resettable for Demdsbu3Demdsbu1Spec {}
