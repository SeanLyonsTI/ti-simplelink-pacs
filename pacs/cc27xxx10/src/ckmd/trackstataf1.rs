#[doc = "Register `TRACKSTATAF1` reader"]
pub type R = crate::R<Trackstataf1Spec>;
#[doc = "Field `LOOPERR` reader - Current AFOSC tracking error This field uses the fractional representation of the actual error(30 fractional bits). The actual error is of format (sign, 9 integer bits, 30 fractional bits)."]
pub type LooperrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:29 - Current AFOSC tracking error This field uses the fractional representation of the actual error(30 fractional bits). The actual error is of format (sign, 9 integer bits, 30 fractional bits)."]
    #[inline(always)]
    pub fn looperr(&self) -> LooperrR {
        LooperrR::new(self.bits & 0x3fff_ffff)
    }
}
#[doc = "AF tracking loop status information\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trackstataf1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Trackstataf1Spec;
impl crate::RegisterSpec for Trackstataf1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trackstataf1::R`](R) reader structure"]
impl crate::Readable for Trackstataf1Spec {}
#[doc = "`reset()` method sets TRACKSTATAF1 to value 0"]
impl crate::Resettable for Trackstataf1Spec {
    const RESET_VALUE: u32 = 0;
}
