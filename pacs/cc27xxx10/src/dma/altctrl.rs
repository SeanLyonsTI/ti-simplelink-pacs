#[doc = "Register `ALTCTRL` reader"]
pub type R = crate::R<AltctrlSpec>;
#[doc = "Field `BASEPTR` reader - This register shows the base address for the alternate data structures and is calculated by module, thus read only"]
pub type BaseptrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - This register shows the base address for the alternate data structures and is calculated by module, thus read only"]
    #[inline(always)]
    pub fn baseptr(&self) -> BaseptrR {
        BaseptrR::new(self.bits)
    }
}
#[doc = "Channel Alternate Control Data Base Pointer Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`altctrl::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AltctrlSpec;
impl crate::RegisterSpec for AltctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`altctrl::R`](R) reader structure"]
impl crate::Readable for AltctrlSpec {}
#[doc = "`reset()` method sets ALTCTRL to value 0x0100"]
impl crate::Resettable for AltctrlSpec {
    const RESET_VALUE: u32 = 0x0100;
}
