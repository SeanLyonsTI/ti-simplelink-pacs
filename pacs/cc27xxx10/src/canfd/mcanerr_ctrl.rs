#[doc = "Register `MCANERR_CTRL` reader"]
pub type R = crate::R<McanerrCtrlSpec>;
#[doc = "Register `MCANERR_CTRL` writer"]
pub type W = crate::W<McanerrCtrlSpec>;
#[doc = "Field `ECC_ENABLE` reader - Enable ECC Generation"]
pub type EccEnableR = crate::BitReader;
#[doc = "Field `ECC_ENABLE` writer - Enable ECC Generation"]
pub type EccEnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ECC_CHECK` reader - Enable ECC Check. ECC is completely bypassed if both ECC_ENABLE and ECC_CHECK are '0'."]
pub type EccCheckR = crate::BitReader;
#[doc = "Field `ECC_CHECK` writer - Enable ECC Check. ECC is completely bypassed if both ECC_ENABLE and ECC_CHECK are '0'."]
pub type EccCheckW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ENABLE_RMW` reader - Enable read-modify-write on partial word writes"]
pub type EnableRmwR = crate::BitReader;
#[doc = "Field `ENABLE_RMW` writer - Enable read-modify-write on partial word writes"]
pub type EnableRmwW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FORCE_SEC` reader - Force single-bit error. Cleared on a writeback or the cycle following the error if ERROR_ONCE is asserted. For write through mode, this applies to writes as well as reads. MCANERR_ERR_CTRL1 and MCANERR_ERR_CTRL2 should be configured prior to setting this bit."]
pub type ForceSecR = crate::BitReader;
#[doc = "Field `FORCE_SEC` writer - Force single-bit error. Cleared on a writeback or the cycle following the error if ERROR_ONCE is asserted. For write through mode, this applies to writes as well as reads. MCANERR_ERR_CTRL1 and MCANERR_ERR_CTRL2 should be configured prior to setting this bit."]
pub type ForceSecW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FORCE_DED` reader - Force double-bit error. Cleared the cycle following the error if ERROR_ONCE is asserted. For write through mode, this applies to writes as well as reads. MCANERR_ERR_CTRL1 and MCANERR_ERR_CTRL2 should be configured prior to setting this bit."]
pub type ForceDedR = crate::BitReader;
#[doc = "Field `FORCE_DED` writer - Force double-bit error. Cleared the cycle following the error if ERROR_ONCE is asserted. For write through mode, this applies to writes as well as reads. MCANERR_ERR_CTRL1 and MCANERR_ERR_CTRL2 should be configured prior to setting this bit."]
pub type ForceDedW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FORCE_N_ROW` reader - Enable single/double-bit error on the next RAM read, regardless of the MCANERR_ERR_CTRL1.ECC_ROW setting. For write through mode, this applies to writes as well as reads."]
pub type ForceNRowR = crate::BitReader;
#[doc = "Field `FORCE_N_ROW` writer - Enable single/double-bit error on the next RAM read, regardless of the MCANERR_ERR_CTRL1.ECC_ROW setting. For write through mode, this applies to writes as well as reads."]
pub type ForceNRowW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ERROR_ONCE` reader - If this bit is set, the FORCE_SEC/FORCE_DED will inject an error to the specified row only once. The FORCE_SEC bit will be cleared once a writeback happens. If writeback is not enabled, this error will be cleared the cycle following the read when the data is corrected. For double-bit errors, the FORCE_DED bit will be cleared the cycle following the double-bit error. Any subsequent reads will not force an error."]
pub type ErrorOnceR = crate::BitReader;
#[doc = "Field `ERROR_ONCE` writer - If this bit is set, the FORCE_SEC/FORCE_DED will inject an error to the specified row only once. The FORCE_SEC bit will be cleared once a writeback happens. If writeback is not enabled, this error will be cleared the cycle following the read when the data is corrected. For double-bit errors, the FORCE_DED bit will be cleared the cycle following the double-bit error. Any subsequent reads will not force an error."]
pub type ErrorOnceW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CHECK_PARITY` reader - Enables parity checking on internal data"]
pub type CheckParityR = crate::BitReader;
#[doc = "Field `CHECK_PARITY` writer - Enables parity checking on internal data"]
pub type CheckParityW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CHECK_SVBUS_TIMEOUT` reader - Enables Serial VBUS timeout mechanism"]
pub type CheckSvbusTimeoutR = crate::BitReader;
#[doc = "Field `CHECK_SVBUS_TIMEOUT` writer - Enables Serial VBUS timeout mechanism"]
pub type CheckSvbusTimeoutW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Enable ECC Generation"]
    #[inline(always)]
    pub fn ecc_enable(&self) -> EccEnableR {
        EccEnableR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enable ECC Check. ECC is completely bypassed if both ECC_ENABLE and ECC_CHECK are '0'."]
    #[inline(always)]
    pub fn ecc_check(&self) -> EccCheckR {
        EccCheckR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Enable read-modify-write on partial word writes"]
    #[inline(always)]
    pub fn enable_rmw(&self) -> EnableRmwR {
        EnableRmwR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Force single-bit error. Cleared on a writeback or the cycle following the error if ERROR_ONCE is asserted. For write through mode, this applies to writes as well as reads. MCANERR_ERR_CTRL1 and MCANERR_ERR_CTRL2 should be configured prior to setting this bit."]
    #[inline(always)]
    pub fn force_sec(&self) -> ForceSecR {
        ForceSecR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Force double-bit error. Cleared the cycle following the error if ERROR_ONCE is asserted. For write through mode, this applies to writes as well as reads. MCANERR_ERR_CTRL1 and MCANERR_ERR_CTRL2 should be configured prior to setting this bit."]
    #[inline(always)]
    pub fn force_ded(&self) -> ForceDedR {
        ForceDedR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Enable single/double-bit error on the next RAM read, regardless of the MCANERR_ERR_CTRL1.ECC_ROW setting. For write through mode, this applies to writes as well as reads."]
    #[inline(always)]
    pub fn force_n_row(&self) -> ForceNRowR {
        ForceNRowR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - If this bit is set, the FORCE_SEC/FORCE_DED will inject an error to the specified row only once. The FORCE_SEC bit will be cleared once a writeback happens. If writeback is not enabled, this error will be cleared the cycle following the read when the data is corrected. For double-bit errors, the FORCE_DED bit will be cleared the cycle following the double-bit error. Any subsequent reads will not force an error."]
    #[inline(always)]
    pub fn error_once(&self) -> ErrorOnceR {
        ErrorOnceR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Enables parity checking on internal data"]
    #[inline(always)]
    pub fn check_parity(&self) -> CheckParityR {
        CheckParityR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Enables Serial VBUS timeout mechanism"]
    #[inline(always)]
    pub fn check_svbus_timeout(&self) -> CheckSvbusTimeoutR {
        CheckSvbusTimeoutR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enable ECC Generation"]
    #[inline(always)]
    #[must_use]
    pub fn ecc_enable(&mut self) -> EccEnableW<McanerrCtrlSpec> {
        EccEnableW::new(self, 0)
    }
    #[doc = "Bit 1 - Enable ECC Check. ECC is completely bypassed if both ECC_ENABLE and ECC_CHECK are '0'."]
    #[inline(always)]
    #[must_use]
    pub fn ecc_check(&mut self) -> EccCheckW<McanerrCtrlSpec> {
        EccCheckW::new(self, 1)
    }
    #[doc = "Bit 2 - Enable read-modify-write on partial word writes"]
    #[inline(always)]
    #[must_use]
    pub fn enable_rmw(&mut self) -> EnableRmwW<McanerrCtrlSpec> {
        EnableRmwW::new(self, 2)
    }
    #[doc = "Bit 3 - Force single-bit error. Cleared on a writeback or the cycle following the error if ERROR_ONCE is asserted. For write through mode, this applies to writes as well as reads. MCANERR_ERR_CTRL1 and MCANERR_ERR_CTRL2 should be configured prior to setting this bit."]
    #[inline(always)]
    #[must_use]
    pub fn force_sec(&mut self) -> ForceSecW<McanerrCtrlSpec> {
        ForceSecW::new(self, 3)
    }
    #[doc = "Bit 4 - Force double-bit error. Cleared the cycle following the error if ERROR_ONCE is asserted. For write through mode, this applies to writes as well as reads. MCANERR_ERR_CTRL1 and MCANERR_ERR_CTRL2 should be configured prior to setting this bit."]
    #[inline(always)]
    #[must_use]
    pub fn force_ded(&mut self) -> ForceDedW<McanerrCtrlSpec> {
        ForceDedW::new(self, 4)
    }
    #[doc = "Bit 5 - Enable single/double-bit error on the next RAM read, regardless of the MCANERR_ERR_CTRL1.ECC_ROW setting. For write through mode, this applies to writes as well as reads."]
    #[inline(always)]
    #[must_use]
    pub fn force_n_row(&mut self) -> ForceNRowW<McanerrCtrlSpec> {
        ForceNRowW::new(self, 5)
    }
    #[doc = "Bit 6 - If this bit is set, the FORCE_SEC/FORCE_DED will inject an error to the specified row only once. The FORCE_SEC bit will be cleared once a writeback happens. If writeback is not enabled, this error will be cleared the cycle following the read when the data is corrected. For double-bit errors, the FORCE_DED bit will be cleared the cycle following the double-bit error. Any subsequent reads will not force an error."]
    #[inline(always)]
    #[must_use]
    pub fn error_once(&mut self) -> ErrorOnceW<McanerrCtrlSpec> {
        ErrorOnceW::new(self, 6)
    }
    #[doc = "Bit 7 - Enables parity checking on internal data"]
    #[inline(always)]
    #[must_use]
    pub fn check_parity(&mut self) -> CheckParityW<McanerrCtrlSpec> {
        CheckParityW::new(self, 7)
    }
    #[doc = "Bit 8 - Enables Serial VBUS timeout mechanism"]
    #[inline(always)]
    #[must_use]
    pub fn check_svbus_timeout(&mut self) -> CheckSvbusTimeoutW<McanerrCtrlSpec> {
        CheckSvbusTimeoutW::new(self, 8)
    }
}
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_ctrl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_ctrl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanerrCtrlSpec;
impl crate::RegisterSpec for McanerrCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanerr_ctrl::R`](R) reader structure"]
impl crate::Readable for McanerrCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`mcanerr_ctrl::W`](W) writer structure"]
impl crate::Writable for McanerrCtrlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCANERR_CTRL to value 0x0187"]
impl crate::Resettable for McanerrCtrlSpec {
    const RESET_VALUE: u32 = 0x0187;
}
