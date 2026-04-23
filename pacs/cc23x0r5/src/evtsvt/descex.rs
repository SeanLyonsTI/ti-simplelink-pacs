#[doc = "Register `DESCEX` reader"]
pub type R = crate::R<DescexSpec>;
#[doc = "Field `NPUB` reader - Number of Publishers"]
pub type NpubR = crate::FieldReader;
#[doc = "Field `NSUB` reader - Number of Subscribers"]
pub type NsubR = crate::FieldReader;
#[doc = "Field `PD` reader - Power Domain. 0 : SVT 1 : ULL"]
pub type PdR = crate::BitReader;
#[doc = "Field `NDMA` reader - Number of DMA output channels"]
pub type NdmaR = crate::FieldReader;
#[doc = "Field `IDMA` reader - Number of DMA input channels"]
pub type IdmaR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:7 - Number of Publishers"]
    #[inline(always)]
    pub fn npub(&self) -> NpubR {
        NpubR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Number of Subscribers"]
    #[inline(always)]
    pub fn nsub(&self) -> NsubR {
        NsubR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - Power Domain. 0 : SVT 1 : ULL"]
    #[inline(always)]
    pub fn pd(&self) -> PdR {
        PdR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:21 - Number of DMA output channels"]
    #[inline(always)]
    pub fn ndma(&self) -> NdmaR {
        NdmaR::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bits 22:31 - Number of DMA input channels"]
    #[inline(always)]
    pub fn idma(&self) -> IdmaR {
        IdmaR::new(((self.bits >> 22) & 0x03ff) as u16)
    }
}
#[doc = "Extended Description This register provides configuration details of the IP to software drivers and end users.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescexSpec;
impl crate::RegisterSpec for DescexSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`descex::R`](R) reader structure"]
impl crate::Readable for DescexSpec {}
#[doc = "`reset()` method sets DESCEX to value 0x0218_2d31"]
impl crate::Resettable for DescexSpec {
    const RESET_VALUE: u32 = 0x0218_2d31;
}
