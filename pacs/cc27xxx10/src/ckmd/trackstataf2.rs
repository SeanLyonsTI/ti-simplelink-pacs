#[doc = "Register `TRACKSTATAF2` reader"]
pub type R = crate::R<Trackstataf2Spec>;
#[doc = "Register `TRACKSTATAF2` writer"]
pub type W = crate::W<Trackstataf2Spec>;
#[doc = "Field `FINETRIM` reader - Current AFOSC Fine-trim value This field uses the internal fractional representation (sign, 5 integer bits, 19 fractional bits). The actual trim value applied to the oscillator is delta-sigma modulated 6 bits non-signed (inverted sign bit + integer bits)."]
pub type FinetrimR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:24 - Current AFOSC Fine-trim value This field uses the internal fractional representation (sign, 5 integer bits, 19 fractional bits). The actual trim value applied to the oscillator is delta-sigma modulated 6 bits non-signed (inverted sign bit + integer bits)."]
    #[inline(always)]
    pub fn finetrim(&self) -> FinetrimR {
        FinetrimR::new(self.bits & 0x01ff_ffff)
    }
}
impl W {}
#[doc = "AF tracking loop status information\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trackstataf2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trackstataf2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Trackstataf2Spec;
impl crate::RegisterSpec for Trackstataf2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trackstataf2::R`](R) reader structure"]
impl crate::Readable for Trackstataf2Spec {}
#[doc = "`write(|w| ..)` method takes [`trackstataf2::W`](W) writer structure"]
impl crate::Writable for Trackstataf2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TRACKSTATAF2 to value 0x01d8_0000"]
impl crate::Resettable for Trackstataf2Spec {
    const RESET_VALUE: u32 = 0x01d8_0000;
}
