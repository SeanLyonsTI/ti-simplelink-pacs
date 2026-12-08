#[doc = "Register `DEMCOHR7_DEMCOHR6` reader"]
pub type R = crate::R<Demcohr7Demcohr6Spec>;
#[doc = "Register `DEMCOHR7_DEMCOHR6` writer"]
pub type W = crate::W<Demcohr7Demcohr6Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr7_demcohr6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr7_demcohr6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr7Demcohr6Spec;
impl crate::RegisterSpec for Demcohr7Demcohr6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr7_demcohr6::R`](R) reader structure"]
impl crate::Readable for Demcohr7Demcohr6Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr7_demcohr6::W`](W) writer structure"]
impl crate::Writable for Demcohr7Demcohr6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR7_DEMCOHR6 to value 0"]
impl crate::Resettable for Demcohr7Demcohr6Spec {}
