#[doc = "Register `VERSION` reader"]
pub type R = crate::R<VersionSpec>;
#[doc = "Field `NUM` reader - IP number"]
pub type NumR = crate::FieldReader;
#[doc = "Field `NUMCMPL` reader - Bit by Bit compliment of IP Number"]
pub type NumcmplR = crate::FieldReader;
#[doc = "Field `PATCHLVL` reader - Hardware Patch Level for this module"]
pub type PatchlvlR = crate::FieldReader;
#[doc = "Field `MINOR` reader - Minor Version release number for this module"]
pub type MinorR = crate::FieldReader;
#[doc = "Field `MAJOR` reader - Major Version release number for this module"]
pub type MajorR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - IP number"]
    #[inline(always)]
    pub fn num(&self) -> NumR {
        NumR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Bit by Bit compliment of IP Number"]
    #[inline(always)]
    pub fn numcmpl(&self) -> NumcmplR {
        NumcmplR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:19 - Hardware Patch Level for this module"]
    #[inline(always)]
    pub fn patchlvl(&self) -> PatchlvlR {
        PatchlvlR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Minor Version release number for this module"]
    #[inline(always)]
    pub fn minor(&self) -> MinorR {
        MinorR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - Major Version release number for this module"]
    #[inline(always)]
    pub fn major(&self) -> MajorR {
        MajorR::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
#[doc = "Version register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`version::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VersionSpec;
impl crate::RegisterSpec for VersionSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`version::R`](R) reader structure"]
impl crate::Readable for VersionSpec {}
#[doc = "`reset()` method sets VERSION to value 0x0431_7d82"]
impl crate::Resettable for VersionSpec {
    const RESET_VALUE: u32 = 0x0431_7d82;
}
