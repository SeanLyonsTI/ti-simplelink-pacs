#[doc = "Register `DESCEX` reader"]
pub type R = crate::R<DescexSpec>;
#[doc = "Field `ROMSZ` reader - ROM size in Kilo Bytes. The total ROM size is (ROMSZ + 1) KB"]
pub type RomszR = crate::FieldReader<u16>;
#[doc = "Field `FLSZ` reader - FLASH size in Kilo Bytes. The total FLASH size is (FLSZ + 1) KB"]
pub type FlszR = crate::FieldReader<u16>;
#[doc = "Field `NBANK` reader - Number of Flash banks"]
pub type NbankR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:14 - ROM size in Kilo Bytes. The total ROM size is (ROMSZ + 1) KB"]
    #[inline(always)]
    pub fn romsz(&self) -> RomszR {
        RomszR::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 15:26 - FLASH size in Kilo Bytes. The total FLASH size is (FLSZ + 1) KB"]
    #[inline(always)]
    pub fn flsz(&self) -> FlszR {
        FlszR::new(((self.bits >> 15) & 0x0fff) as u16)
    }
    #[doc = "Bits 27:28 - Number of Flash banks"]
    #[inline(always)]
    pub fn nbank(&self) -> NbankR {
        NbankR::new(((self.bits >> 27) & 3) as u8)
    }
}
#[doc = "Extended Description Register.This register describes the configuration of VIMS.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescexSpec;
impl crate::RegisterSpec for DescexSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`descex::R`](R) reader structure"]
impl crate::Readable for DescexSpec {}
#[doc = "`reset()` method sets DESCEX to value 0x11ff_801f"]
impl crate::Resettable for DescexSpec {
    const RESET_VALUE: u32 = 0x11ff_801f;
}
