#[doc = "Register `MCAN_CREL` reader"]
pub type R = crate::R<McanCrelSpec>;
#[doc = "Field `DAY` reader - Time Stamp Day. Two digits, BCD-coded."]
pub type DayR = crate::FieldReader;
#[doc = "Field `MON` reader - Time Stamp Month. Two digits, BCD-coded."]
pub type MonR = crate::FieldReader;
#[doc = "Field `YEAR` reader - Time Stamp Year. One digit, BCD-coded."]
pub type YearR = crate::FieldReader;
#[doc = "Field `SUBSTEP` reader - Sub-Step of Core Release. One digit, BCD-coded."]
pub type SubstepR = crate::FieldReader;
#[doc = "Field `STEP` reader - Step of Core Release. One digit, BCD-coded."]
pub type StepR = crate::FieldReader;
#[doc = "Field `REL` reader - Core Release. One digit, BCD-coded."]
pub type RelR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Time Stamp Day. Two digits, BCD-coded."]
    #[inline(always)]
    pub fn day(&self) -> DayR {
        DayR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Time Stamp Month. Two digits, BCD-coded."]
    #[inline(always)]
    pub fn mon(&self) -> MonR {
        MonR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:19 - Time Stamp Year. One digit, BCD-coded."]
    #[inline(always)]
    pub fn year(&self) -> YearR {
        YearR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Sub-Step of Core Release. One digit, BCD-coded."]
    #[inline(always)]
    pub fn substep(&self) -> SubstepR {
        SubstepR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - Step of Core Release. One digit, BCD-coded."]
    #[inline(always)]
    pub fn step(&self) -> StepR {
        StepR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Core Release. One digit, BCD-coded."]
    #[inline(always)]
    pub fn rel(&self) -> RelR {
        RelR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "MCAN Core Release Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_crel::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanCrelSpec;
impl crate::RegisterSpec for McanCrelSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcan_crel::R`](R) reader structure"]
impl crate::Readable for McanCrelSpec {}
#[doc = "`reset()` method sets MCAN_CREL to value 0x3238_0608"]
impl crate::Resettable for McanCrelSpec {
    const RESET_VALUE: u32 = 0x3238_0608;
}
