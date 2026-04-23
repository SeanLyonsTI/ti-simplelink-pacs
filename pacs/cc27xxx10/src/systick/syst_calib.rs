#[doc = "Register `SYST_CALIB` reader"]
pub type R = crate::R<SystCalibSpec>;
#[doc = "Register `SYST_CALIB` writer"]
pub type W = crate::W<SystCalibSpec>;
#[doc = "Field `TENMS` reader - Reload value for 10ms (100Hz) timing, subject to system clock skew errors. If the value reads as zero, the calibration value is not known."]
pub type TenmsR = crate::FieldReader<u32>;
#[doc = "Field `RES24` reader - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
pub type Res24R = crate::FieldReader;
#[doc = "Field `SKEW` reader - Indicates whether the TENMS value is exact"]
pub type SkewR = crate::BitReader;
#[doc = "Field `RES24_2` reader - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
pub type Res24_2R = crate::BitReader;
impl R {
    #[doc = "Bits 0:23 - Reload value for 10ms (100Hz) timing, subject to system clock skew errors. If the value reads as zero, the calibration value is not known."]
    #[inline(always)]
    pub fn tenms(&self) -> TenmsR {
        TenmsR::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 24:29 - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
    #[inline(always)]
    pub fn res24(&self) -> Res24R {
        Res24R::new(((self.bits >> 24) & 0x3f) as u8)
    }
    #[doc = "Bit 30 - Indicates whether the TENMS value is exact"]
    #[inline(always)]
    pub fn skew(&self) -> SkewR {
        SkewR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
    #[inline(always)]
    pub fn res24_2(&self) -> Res24_2R {
        Res24_2R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {}
#[doc = "Indicates the SysTick calibration value and parameters for the selected security state\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`syst_calib::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`syst_calib::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystCalibSpec;
impl crate::RegisterSpec for SystCalibSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syst_calib::R`](R) reader structure"]
impl crate::Readable for SystCalibSpec {}
#[doc = "`write(|w| ..)` method takes [`syst_calib::W`](W) writer structure"]
impl crate::Writable for SystCalibSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SYST_CALIB to value 0"]
impl crate::Resettable for SystCalibSpec {
    const RESET_VALUE: u32 = 0;
}
