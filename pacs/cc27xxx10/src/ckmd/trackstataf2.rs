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
#[doc = "AF tracking loop status information\n\nYou can [`read`](crate::Reg::read) this register and get [`trackstataf2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`trackstataf2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Trackstataf2Spec;
impl crate::RegisterSpec for Trackstataf2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trackstataf2::R`](R) reader structure"]
impl crate::Readable for Trackstataf2Spec {}
#[doc = "`write(|w| ..)` method takes [`trackstataf2::W`](W) writer structure"]
impl crate::Writable for Trackstataf2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TRACKSTATAF2 to value 0x01d8_0000"]
impl crate::Resettable for Trackstataf2Spec {
    const RESET_VALUE: u32 = 0x01d8_0000;
}
