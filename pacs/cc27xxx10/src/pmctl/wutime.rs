#[doc = "Register `WUTIME` reader"]
pub type R = crate::R<WutimeSpec>;
#[doc = "Field `HFXTWU` reader - HFXT wakeup time. Gives the time (in us) from HFSOC is running until HFXT auto enable is triggered. Measurement is enabled when PREPUCTL.WUTIMEN is set."]
pub type HfxtwuR = crate::FieldReader;
#[doc = "Field `DIGWU` reader - Digital wakeup time. Gives the time (in us) from HFSOC is running until CPU execution starts. Measurement is enabled when PREPUCTL.WUTIMEN is set."]
pub type DigwuR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - HFXT wakeup time. Gives the time (in us) from HFSOC is running until HFXT auto enable is triggered. Measurement is enabled when PREPUCTL.WUTIMEN is set."]
    #[inline(always)]
    pub fn hfxtwu(&self) -> HfxtwuR {
        HfxtwuR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Digital wakeup time. Gives the time (in us) from HFSOC is running until CPU execution starts. Measurement is enabled when PREPUCTL.WUTIMEN is set."]
    #[inline(always)]
    pub fn digwu(&self) -> DigwuR {
        DigwuR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[doc = "WakeUp Time Register. This register contains the measured wakeup times from STANDBY mode.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wutime::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WutimeSpec;
impl crate::RegisterSpec for WutimeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wutime::R`](R) reader structure"]
impl crate::Readable for WutimeSpec {}
#[doc = "`reset()` method sets WUTIME to value 0"]
impl crate::Resettable for WutimeSpec {
    const RESET_VALUE: u32 = 0;
}
