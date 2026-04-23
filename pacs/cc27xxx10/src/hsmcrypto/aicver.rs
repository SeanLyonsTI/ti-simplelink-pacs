#[doc = "Register `AICVER` reader"]
pub type R = crate::R<AicverSpec>;
#[doc = "Field `NUM` reader - These bits encode the AIC number."]
pub type NumR = crate::FieldReader;
#[doc = "Field `NUMCMPL` reader - These bits simply contain the complement of bits \\[7:0\\], used by a driver to ascertain that this version register is indeed read."]
pub type NumcmplR = crate::FieldReader;
#[doc = "Field `PATCHLVL` reader - These bits encode the hardware patch level for the AIC module, starting at value 0 on the first release."]
pub type PatchlvlR = crate::FieldReader;
#[doc = "Field `MINORVER` reader - These bits encode the minor version number for the AIC module."]
pub type MinorverR = crate::FieldReader;
#[doc = "Field `MAJORVER` reader - These bits encode the major version number for the AIC module."]
pub type MajorverR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - These bits encode the AIC number."]
    #[inline(always)]
    pub fn num(&self) -> NumR {
        NumR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - These bits simply contain the complement of bits \\[7:0\\], used by a driver to ascertain that this version register is indeed read."]
    #[inline(always)]
    pub fn numcmpl(&self) -> NumcmplR {
        NumcmplR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:19 - These bits encode the hardware patch level for the AIC module, starting at value 0 on the first release."]
    #[inline(always)]
    pub fn patchlvl(&self) -> PatchlvlR {
        PatchlvlR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - These bits encode the minor version number for the AIC module."]
    #[inline(always)]
    pub fn minorver(&self) -> MinorverR {
        MinorverR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - These bits encode the major version number for the AIC module."]
    #[inline(always)]
    pub fn majorver(&self) -> MajorverR {
        MajorverR::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
#[doc = "AIC Version Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicver::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AicverSpec;
impl crate::RegisterSpec for AicverSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aicver::R`](R) reader structure"]
impl crate::Readable for AicverSpec {}
#[doc = "`reset()` method sets AICVER to value 0x0140_36c9"]
impl crate::Resettable for AicverSpec {
    const RESET_VALUE: u32 = 0x0140_36c9;
}
