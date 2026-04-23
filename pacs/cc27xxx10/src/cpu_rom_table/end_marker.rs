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
#[doc = "end of the rom for discovery\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`end_marker::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`end_marker::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EndMarkerSpec;
impl crate::RegisterSpec for EndMarkerSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`end_marker::R`](R) reader structure"]
impl crate::Readable for EndMarkerSpec {}
#[doc = "`write(|w| ..)` method takes [`end_marker::W`](W) writer structure"]
impl crate::Writable for EndMarkerSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets END_MARKER to value 0"]
impl crate::Resettable for EndMarkerSpec {
    const RESET_VALUE: u32 = 0;
}
