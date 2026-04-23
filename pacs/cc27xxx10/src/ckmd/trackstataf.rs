#[doc = "Register `TRACKSTATAF` reader"]
pub type R = crate::R<TrackstatafSpec>;
#[doc = "Field `FINETRIM` reader - Current AFOSC Fine-trim value This field uses the internal fractional representation (sign, 5 integer bits, 7 fractional bits). The actual fine trim value of format (sign, 5 integer bits, 19 fractional bits) is saturated to (sign, 5 integer bits, 7 fractional bits). The actual trim value applied to the oscillator is delta-sigma modulated 6 bits non-signed (inverted sign bit + integer bits)."]
pub type FinetrimR = crate::FieldReader<u16>;
#[doc = "Field `LOOPERR` reader - Current AFOSC tracking error This field uses the internal fractional representation (sign, 9 integer bits, 4 fractional bits). The actual fine trim value of format (sign, 9 integer bits, 30 fractional bits) is saturated to (sign, 9 integer bits, 4 fractional bits)."]
pub type LooperrR = crate::FieldReader<u16>;
#[doc = "Field `LOOPERRVLD` reader - Current AFOSC tracking error valid This bit is one if the tracking loop is running and the error value is valid."]
pub type LooperrvldR = crate::BitReader;
impl R {
    #[doc = "Bits 0:12 - Current AFOSC Fine-trim value This field uses the internal fractional representation (sign, 5 integer bits, 7 fractional bits). The actual fine trim value of format (sign, 5 integer bits, 19 fractional bits) is saturated to (sign, 5 integer bits, 7 fractional bits). The actual trim value applied to the oscillator is delta-sigma modulated 6 bits non-signed (inverted sign bit + integer bits)."]
    #[inline(always)]
    pub fn finetrim(&self) -> FinetrimR {
        FinetrimR::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bits 16:29 - Current AFOSC tracking error This field uses the internal fractional representation (sign, 9 integer bits, 4 fractional bits). The actual fine trim value of format (sign, 9 integer bits, 30 fractional bits) is saturated to (sign, 9 integer bits, 4 fractional bits)."]
    #[inline(always)]
    pub fn looperr(&self) -> LooperrR {
        LooperrR::new(((self.bits >> 16) & 0x3fff) as u16)
    }
    #[doc = "Bit 31 - Current AFOSC tracking error valid This bit is one if the tracking loop is running and the error value is valid."]
    #[inline(always)]
    pub fn looperrvld(&self) -> LooperrvldR {
        LooperrvldR::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "AF tracking loop status information\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trackstataf::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TrackstatafSpec;
impl crate::RegisterSpec for TrackstatafSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trackstataf::R`](R) reader structure"]
impl crate::Readable for TrackstatafSpec {}
#[doc = "`reset()` method sets TRACKSTATAF to value 0x1d80"]
impl crate::Resettable for TrackstatafSpec {
    const RESET_VALUE: u32 = 0x1d80;
}
