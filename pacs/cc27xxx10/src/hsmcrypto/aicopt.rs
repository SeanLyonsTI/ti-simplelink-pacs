#[doc = "Register `AICOPT` reader"]
pub type R = crate::R<AicoptSpec>;
#[doc = "Field `INPUTS` reader - The number of interrupt request inputs."]
pub type InputsR = crate::FieldReader;
#[doc = "Field `EXTRMAP` reader - Extended register map."]
pub type ExtrmapR = crate::BitReader;
#[doc = "Field `MINRMAP` reader - Mini register map."]
pub type MinrmapR = crate::BitReader;
impl R {
    #[doc = "Bits 0:5 - The number of interrupt request inputs."]
    #[inline(always)]
    pub fn inputs(&self) -> InputsR {
        InputsR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 7 - Extended register map."]
    #[inline(always)]
    pub fn extrmap(&self) -> ExtrmapR {
        ExtrmapR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Mini register map."]
    #[inline(always)]
    pub fn minrmap(&self) -> MinrmapR {
        MinrmapR::new(((self.bits >> 8) & 1) != 0)
    }
}
#[doc = "AIC Options Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicopt::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AicoptSpec;
impl crate::RegisterSpec for AicoptSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aicopt::R`](R) reader structure"]
impl crate::Readable for AicoptSpec {}
#[doc = "`reset()` method sets AICOPT to value 0x05"]
impl crate::Resettable for AicoptSpec {
    const RESET_VALUE: u32 = 0x05;
}
