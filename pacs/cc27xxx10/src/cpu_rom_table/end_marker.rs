#[doc = "Register `END_MARKER` reader"]
pub type R = crate::R<EndMarkerSpec>;
#[doc = "Register `END_MARKER` writer"]
pub type W = crate::W<EndMarkerSpec>;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new(self.bits)
    }
}
impl W {}
#[doc = "end of the rom for discovery\n\nYou can [`read`](crate::Reg::read) this register and get [`end_marker::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`end_marker::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EndMarkerSpec;
impl crate::RegisterSpec for EndMarkerSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`end_marker::R`](R) reader structure"]
impl crate::Readable for EndMarkerSpec {}
#[doc = "`write(|w| ..)` method takes [`end_marker::W`](W) writer structure"]
impl crate::Writable for EndMarkerSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets END_MARKER to value 0"]
impl crate::Resettable for EndMarkerSpec {}
