#[doc = "Register `EVTCLR3` reader"]
pub type R = crate::R<Evtclr3Spec>;
#[doc = "Register `EVTCLR3` writer"]
pub type W = crate::W<Evtclr3Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`evtclr3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`evtclr3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtclr3Spec;
impl crate::RegisterSpec for Evtclr3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtclr3::R`](R) reader structure"]
impl crate::Readable for Evtclr3Spec {}
#[doc = "`write(|w| ..)` method takes [`evtclr3::W`](W) writer structure"]
impl crate::Writable for Evtclr3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EVTCLR3 to value 0"]
impl crate::Resettable for Evtclr3Spec {}
