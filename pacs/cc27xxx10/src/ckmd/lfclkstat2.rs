#[doc = "Register `LFCLKSTAT2` reader"]
pub type R = crate::R<Lfclkstat2Spec>;
#[doc = "Field `MAINGEAR` reader - The value of main gear in LF filter. The main gear increments when the sub gear crosses 7."]
pub type MaingearR = crate::FieldReader;
#[doc = "Field `SUBGEAR` reader - The value of sub gear in LF filter. It counts from 0 to 7."]
pub type SubgearR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:3 - The value of main gear in LF filter. The main gear increments when the sub gear crosses 7."]
    #[inline(always)]
    pub fn maingear(&self) -> MaingearR {
        MaingearR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:6 - The value of sub gear in LF filter. It counts from 0 to 7."]
    #[inline(always)]
    pub fn subgear(&self) -> SubgearR {
        SubgearR::new(((self.bits >> 4) & 7) as u8)
    }
}
#[doc = "Low-frequency clock status-2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfclkstat2::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Lfclkstat2Spec;
impl crate::RegisterSpec for Lfclkstat2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lfclkstat2::R`](R) reader structure"]
impl crate::Readable for Lfclkstat2Spec {}
#[doc = "`reset()` method sets LFCLKSTAT2 to value 0"]
impl crate::Resettable for Lfclkstat2Spec {
    const RESET_VALUE: u32 = 0;
}
