#[doc = "Register `AONRSTA1` reader"]
pub type R = crate::R<Aonrsta1Spec>;
#[doc = "Field `FLAG` reader - State of the AON register flags"]
pub type FlagR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:17 - State of the AON register flags"]
    #[inline(always)]
    pub fn flag(&self) -> FlagR {
        FlagR::new(self.bits & 0x0003_ffff)
    }
}
#[doc = "AON Register Status 1. This register contains the general purpose AON flags for SW, and is updated through AONRSET1.FLAG and AONRCLR1.FLAG. The register is only reset on a POR event.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aonrsta1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Aonrsta1Spec;
impl crate::RegisterSpec for Aonrsta1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aonrsta1::R`](R) reader structure"]
impl crate::Readable for Aonrsta1Spec {}
#[doc = "`reset()` method sets AONRSTA1 to value 0"]
impl crate::Resettable for Aonrsta1Spec {
    const RESET_VALUE: u32 = 0;
}
