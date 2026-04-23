#[doc = "Register `MCANERR_ERR_STAT3` reader"]
pub type R = crate::R<McanerrErrStat3Spec>;
#[doc = "Register `MCANERR_ERR_STAT3` writer"]
pub type W = crate::W<McanerrErrStat3Spec>;
#[doc = "Field `WB_PEND` reader - Delayed Write Back Pending Status 0 No write back pending 1 An ECC data correction write back is pending"]
pub type WbPendR = crate::BitReader;
#[doc = "Field `SVBUS_TIMEOUT` reader - Serial VBUS Timeout Flag. Write 1 to set."]
pub type SvbusTimeoutR = crate::BitReader;
#[doc = "Field `SVBUS_TIMEOUT` writer - Serial VBUS Timeout Flag. Write 1 to set."]
pub type SvbusTimeoutW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLR_SVBUS_TIMEOUT` reader - Write 1 to clear the Serial VBUS Timeout Flag"]
pub type ClrSvbusTimeoutR = crate::BitReader;
#[doc = "Field `CLR_SVBUS_TIMEOUT` writer - Write 1 to clear the Serial VBUS Timeout Flag"]
pub type ClrSvbusTimeoutW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Delayed Write Back Pending Status 0 No write back pending 1 An ECC data correction write back is pending"]
    #[inline(always)]
    pub fn wb_pend(&self) -> WbPendR {
        WbPendR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Serial VBUS Timeout Flag. Write 1 to set."]
    #[inline(always)]
    pub fn svbus_timeout(&self) -> SvbusTimeoutR {
        SvbusTimeoutR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 9 - Write 1 to clear the Serial VBUS Timeout Flag"]
    #[inline(always)]
    pub fn clr_svbus_timeout(&self) -> ClrSvbusTimeoutR {
        ClrSvbusTimeoutR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - Serial VBUS Timeout Flag. Write 1 to set."]
    #[inline(always)]
    #[must_use]
    pub fn svbus_timeout(&mut self) -> SvbusTimeoutW<McanerrErrStat3Spec> {
        SvbusTimeoutW::new(self, 1)
    }
    #[doc = "Bit 9 - Write 1 to clear the Serial VBUS Timeout Flag"]
    #[inline(always)]
    #[must_use]
    pub fn clr_svbus_timeout(&mut self) -> ClrSvbusTimeoutW<McanerrErrStat3Spec> {
        ClrSvbusTimeoutW::new(self, 9)
    }
}
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_err_stat3::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_err_stat3::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanerrErrStat3Spec;
impl crate::RegisterSpec for McanerrErrStat3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanerr_err_stat3::R`](R) reader structure"]
impl crate::Readable for McanerrErrStat3Spec {}
#[doc = "`write(|w| ..)` method takes [`mcanerr_err_stat3::W`](W) writer structure"]
impl crate::Writable for McanerrErrStat3Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCANERR_ERR_STAT3 to value 0"]
impl crate::Resettable for McanerrErrStat3Spec {
    const RESET_VALUE: u32 = 0;
}
