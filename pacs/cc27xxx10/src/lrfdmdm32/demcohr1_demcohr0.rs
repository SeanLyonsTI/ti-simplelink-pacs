#[doc = "Register `DEMCOHR1_DEMCOHR0` reader"]
pub type R = crate::R<Demcohr1Demcohr0Spec>;
#[doc = "Register `DEMCOHR1_DEMCOHR0` writer"]
pub type W = crate::W<Demcohr1Demcohr0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr1_demcohr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr1_demcohr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr1Demcohr0Spec;
impl crate::RegisterSpec for Demcohr1Demcohr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr1_demcohr0::R`](R) reader structure"]
impl crate::Readable for Demcohr1Demcohr0Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr1_demcohr0::W`](W) writer structure"]
impl crate::Writable for Demcohr1Demcohr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR1_DEMCOHR0 to value 0"]
impl crate::Resettable for Demcohr1Demcohr0Spec {}
