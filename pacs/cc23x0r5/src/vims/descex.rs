#[doc = "Register `DESCEX` reader"]
pub type R = crate::R<DescexSpec>;
#[doc = "Field `ROMSZ` reader - Provides the size of ROM in Bytes."]
pub type RomszR = crate::FieldReader<u16>;
#[doc = "Field `FLSZ` reader - This provides the total FLASH size in Kilo Bytes. The total FLASH size is (FLSZ + 1)KB"]
pub type FlszR = crate::FieldReader<u16>;
#[doc = "Field `NBANK` reader - Provides the FLASH Bank count"]
pub type NbankR = crate::BitReader;
impl R {
    #[doc = "Bits 0:14 - Provides the size of ROM in Bytes."]
    #[inline(always)]
    pub fn romsz(&self) -> RomszR {
        RomszR::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 15:26 - This provides the total FLASH size in Kilo Bytes. The total FLASH size is (FLSZ + 1)KB"]
    #[inline(always)]
    pub fn flsz(&self) -> FlszR {
        FlszR::new(((self.bits >> 15) & 0x0fff) as u16)
    }
    #[doc = "Bit 27 - Provides the FLASH Bank count"]
    #[inline(always)]
    pub fn nbank(&self) -> NbankR {
        NbankR::new(((self.bits >> 27) & 1) != 0)
    }
}
#[doc = "Extended Description Register. This register provides configuration details of the IP to software drivers and end users.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescexSpec;
impl crate::RegisterSpec for DescexSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`descex::R`](R) reader structure"]
impl crate::Readable for DescexSpec {}
#[doc = "`reset()` method sets DESCEX to value 0x08ff_b000"]
impl crate::Resettable for DescexSpec {
    const RESET_VALUE: u32 = 0x08ff_b000;
}
