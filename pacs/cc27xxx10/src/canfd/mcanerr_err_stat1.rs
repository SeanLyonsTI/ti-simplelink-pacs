#[doc = "Register `MCANERR_ERR_STAT1` reader"]
pub type R = crate::R<McanerrErrStat1Spec>;
#[doc = "Register `MCANERR_ERR_STAT1` writer"]
pub type W = crate::W<McanerrErrStat1Spec>;
#[doc = "Field `ECC_SEC` reader - Single Bit Error Corrected Status. A 2-bit saturating counter of the number of SEC errors that have occurred since last cleared. 0 No single-bit error detected 1 One single-bit error was detected and corrected 2 Two single-bit errors were detected and corrected 3 Three single-bit errors were detected and corrected A write of a non-zero value to this bit field increments it by the value provided."]
pub type EccSecR = crate::FieldReader;
#[doc = "Field `ECC_SEC` writer - Single Bit Error Corrected Status. A 2-bit saturating counter of the number of SEC errors that have occurred since last cleared. 0 No single-bit error detected 1 One single-bit error was detected and corrected 2 Two single-bit errors were detected and corrected 3 Three single-bit errors were detected and corrected A write of a non-zero value to this bit field increments it by the value provided."]
pub type EccSecW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ECC_DED` reader - Double Bit Error Detected Status. A 2-bit saturating counter of the number of DED errors that have occurred since last cleared. 0 No double-bit error detected 1 One double-bit error was detected 2 Two double-bit errors were detected 3 Three double-bit errors were detected A write of a non-zero value to this bit field increments it by the value provided."]
pub type EccDedR = crate::FieldReader;
#[doc = "Field `ECC_DED` writer - Double Bit Error Detected Status. A 2-bit saturating counter of the number of DED errors that have occurred since last cleared. 0 No double-bit error detected 1 One double-bit error was detected 2 Two double-bit errors were detected 3 Three double-bit errors were detected A write of a non-zero value to this bit field increments it by the value provided."]
pub type EccDedW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ECC_OTHER` reader - SEC While Writeback Error Status 0 No SEC error while writeback pending 1 Indicates that successive single-bit errors have occurred while a writeback is still pending"]
pub type EccOtherR = crate::BitReader;
#[doc = "Field `ECC_OTHER` writer - SEC While Writeback Error Status 0 No SEC error while writeback pending 1 Indicates that successive single-bit errors have occurred while a writeback is still pending"]
pub type EccOtherW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PARITY_ERROR` reader - Parity Error Status. A 2-bit saturating counter of the number of parity errors that have occurred since last cleared. 0 No parity error detected 1 One parity error was detected 2 Two parity errors were detected 3 Three parity errors were detected A write of a non-zero value to this bit field increments it by the value provided."]
pub type ParityErrorR = crate::FieldReader;
#[doc = "Field `PARITY_ERROR` writer - Parity Error Status. A 2-bit saturating counter of the number of parity errors that have occurred since last cleared. 0 No parity error detected 1 One parity error was detected 2 Two parity errors were detected 3 Three parity errors were detected A write of a non-zero value to this bit field increments it by the value provided."]
pub type ParityErrorW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CTRL_REG_ERROR` reader - Control Register Error. A bit field in the control register is in an ambiguous state. This means that the redundancy registers have detected a state where not all values are the same and has defaulted to the reset state. S/W needs to re-write these registers to a known state. A write of 1 will set this interrupt flag."]
pub type CtrlRegErrorR = crate::BitReader;
#[doc = "Field `CTRL_REG_ERROR` writer - Control Register Error. A bit field in the control register is in an ambiguous state. This means that the redundancy registers have detected a state where not all values are the same and has defaulted to the reset state. S/W needs to re-write these registers to a known state. A write of 1 will set this interrupt flag."]
pub type CtrlRegErrorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLR_ECC_SEC` reader - Clear ECC_SEC. A write of a non-zero value to this bit field decrements the ECC_SEC bit field by the value provided."]
pub type ClrEccSecR = crate::FieldReader;
#[doc = "Field `CLR_ECC_SEC` writer - Clear ECC_SEC. A write of a non-zero value to this bit field decrements the ECC_SEC bit field by the value provided."]
pub type ClrEccSecW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CLR_ECC_DED` reader - Clear ECC_DED. A write of a non-zero value to this bit field decrements the ECC_DED bit field by the value provided."]
pub type ClrEccDedR = crate::FieldReader;
#[doc = "Field `CLR_ECC_DED` writer - Clear ECC_DED. A write of a non-zero value to this bit field decrements the ECC_DED bit field by the value provided."]
pub type ClrEccDedW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CLR_ECC_OTHER` reader - Writing a '1' clears the ECC_OTHER bit."]
pub type ClrEccOtherR = crate::BitReader;
#[doc = "Field `CLR_ECC_OTHER` writer - Writing a '1' clears the ECC_OTHER bit."]
pub type ClrEccOtherW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLR_PARITY_ERROR` reader - Clear Parity Error. A write of a non-zero value to this bit field decrements the PARITY_ERROR bit field by the value provided."]
pub type ClrParityErrorR = crate::FieldReader;
#[doc = "Field `CLR_PARITY_ERROR` writer - Clear Parity Error. A write of a non-zero value to this bit field decrements the PARITY_ERROR bit field by the value provided."]
pub type ClrParityErrorW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CLR_CTRL_REG_ERROR` reader - Writing a '1' clears the CTRL_REG_ERROR bit"]
pub type ClrCtrlRegErrorR = crate::BitReader;
#[doc = "Field `CLR_CTRL_REG_ERROR` writer - Writing a '1' clears the CTRL_REG_ERROR bit"]
pub type ClrCtrlRegErrorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ECC_BIT1` reader - ECC Error Bit Position. Indicates the bit position in the RAM data that is in error on an SEC error. Only valid on an SEC error. 0 Bit 0 is in error 1 Bit 1 is in error 2 Bit 2 is in error 3 Bit 3 is in error ... 31 Bit 31 is in error $gt;32 Invalid"]
pub type EccBit1R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:1 - Single Bit Error Corrected Status. A 2-bit saturating counter of the number of SEC errors that have occurred since last cleared. 0 No single-bit error detected 1 One single-bit error was detected and corrected 2 Two single-bit errors were detected and corrected 3 Three single-bit errors were detected and corrected A write of a non-zero value to this bit field increments it by the value provided."]
    #[inline(always)]
    pub fn ecc_sec(&self) -> EccSecR {
        EccSecR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Double Bit Error Detected Status. A 2-bit saturating counter of the number of DED errors that have occurred since last cleared. 0 No double-bit error detected 1 One double-bit error was detected 2 Two double-bit errors were detected 3 Three double-bit errors were detected A write of a non-zero value to this bit field increments it by the value provided."]
    #[inline(always)]
    pub fn ecc_ded(&self) -> EccDedR {
        EccDedR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - SEC While Writeback Error Status 0 No SEC error while writeback pending 1 Indicates that successive single-bit errors have occurred while a writeback is still pending"]
    #[inline(always)]
    pub fn ecc_other(&self) -> EccOtherR {
        EccOtherR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - Parity Error Status. A 2-bit saturating counter of the number of parity errors that have occurred since last cleared. 0 No parity error detected 1 One parity error was detected 2 Two parity errors were detected 3 Three parity errors were detected A write of a non-zero value to this bit field increments it by the value provided."]
    #[inline(always)]
    pub fn parity_error(&self) -> ParityErrorR {
        ParityErrorR::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bit 7 - Control Register Error. A bit field in the control register is in an ambiguous state. This means that the redundancy registers have detected a state where not all values are the same and has defaulted to the reset state. S/W needs to re-write these registers to a known state. A write of 1 will set this interrupt flag."]
    #[inline(always)]
    pub fn ctrl_reg_error(&self) -> CtrlRegErrorR {
        CtrlRegErrorR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Clear ECC_SEC. A write of a non-zero value to this bit field decrements the ECC_SEC bit field by the value provided."]
    #[inline(always)]
    pub fn clr_ecc_sec(&self) -> ClrEccSecR {
        ClrEccSecR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Clear ECC_DED. A write of a non-zero value to this bit field decrements the ECC_DED bit field by the value provided."]
    #[inline(always)]
    pub fn clr_ecc_ded(&self) -> ClrEccDedR {
        ClrEccDedR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bit 12 - Writing a '1' clears the ECC_OTHER bit."]
    #[inline(always)]
    pub fn clr_ecc_other(&self) -> ClrEccOtherR {
        ClrEccOtherR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:14 - Clear Parity Error. A write of a non-zero value to this bit field decrements the PARITY_ERROR bit field by the value provided."]
    #[inline(always)]
    pub fn clr_parity_error(&self) -> ClrParityErrorR {
        ClrParityErrorR::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - Writing a '1' clears the CTRL_REG_ERROR bit"]
    #[inline(always)]
    pub fn clr_ctrl_reg_error(&self) -> ClrCtrlRegErrorR {
        ClrCtrlRegErrorR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:31 - ECC Error Bit Position. Indicates the bit position in the RAM data that is in error on an SEC error. Only valid on an SEC error. 0 Bit 0 is in error 1 Bit 1 is in error 2 Bit 2 is in error 3 Bit 3 is in error ... 31 Bit 31 is in error $gt;32 Invalid"]
    #[inline(always)]
    pub fn ecc_bit1(&self) -> EccBit1R {
        EccBit1R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:1 - Single Bit Error Corrected Status. A 2-bit saturating counter of the number of SEC errors that have occurred since last cleared. 0 No single-bit error detected 1 One single-bit error was detected and corrected 2 Two single-bit errors were detected and corrected 3 Three single-bit errors were detected and corrected A write of a non-zero value to this bit field increments it by the value provided."]
    #[inline(always)]
    #[must_use]
    pub fn ecc_sec(&mut self) -> EccSecW<McanerrErrStat1Spec> {
        EccSecW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Double Bit Error Detected Status. A 2-bit saturating counter of the number of DED errors that have occurred since last cleared. 0 No double-bit error detected 1 One double-bit error was detected 2 Two double-bit errors were detected 3 Three double-bit errors were detected A write of a non-zero value to this bit field increments it by the value provided."]
    #[inline(always)]
    #[must_use]
    pub fn ecc_ded(&mut self) -> EccDedW<McanerrErrStat1Spec> {
        EccDedW::new(self, 2)
    }
    #[doc = "Bit 4 - SEC While Writeback Error Status 0 No SEC error while writeback pending 1 Indicates that successive single-bit errors have occurred while a writeback is still pending"]
    #[inline(always)]
    #[must_use]
    pub fn ecc_other(&mut self) -> EccOtherW<McanerrErrStat1Spec> {
        EccOtherW::new(self, 4)
    }
    #[doc = "Bits 5:6 - Parity Error Status. A 2-bit saturating counter of the number of parity errors that have occurred since last cleared. 0 No parity error detected 1 One parity error was detected 2 Two parity errors were detected 3 Three parity errors were detected A write of a non-zero value to this bit field increments it by the value provided."]
    #[inline(always)]
    #[must_use]
    pub fn parity_error(&mut self) -> ParityErrorW<McanerrErrStat1Spec> {
        ParityErrorW::new(self, 5)
    }
    #[doc = "Bit 7 - Control Register Error. A bit field in the control register is in an ambiguous state. This means that the redundancy registers have detected a state where not all values are the same and has defaulted to the reset state. S/W needs to re-write these registers to a known state. A write of 1 will set this interrupt flag."]
    #[inline(always)]
    #[must_use]
    pub fn ctrl_reg_error(&mut self) -> CtrlRegErrorW<McanerrErrStat1Spec> {
        CtrlRegErrorW::new(self, 7)
    }
    #[doc = "Bits 8:9 - Clear ECC_SEC. A write of a non-zero value to this bit field decrements the ECC_SEC bit field by the value provided."]
    #[inline(always)]
    #[must_use]
    pub fn clr_ecc_sec(&mut self) -> ClrEccSecW<McanerrErrStat1Spec> {
        ClrEccSecW::new(self, 8)
    }
    #[doc = "Bits 10:11 - Clear ECC_DED. A write of a non-zero value to this bit field decrements the ECC_DED bit field by the value provided."]
    #[inline(always)]
    #[must_use]
    pub fn clr_ecc_ded(&mut self) -> ClrEccDedW<McanerrErrStat1Spec> {
        ClrEccDedW::new(self, 10)
    }
    #[doc = "Bit 12 - Writing a '1' clears the ECC_OTHER bit."]
    #[inline(always)]
    #[must_use]
    pub fn clr_ecc_other(&mut self) -> ClrEccOtherW<McanerrErrStat1Spec> {
        ClrEccOtherW::new(self, 12)
    }
    #[doc = "Bits 13:14 - Clear Parity Error. A write of a non-zero value to this bit field decrements the PARITY_ERROR bit field by the value provided."]
    #[inline(always)]
    #[must_use]
    pub fn clr_parity_error(&mut self) -> ClrParityErrorW<McanerrErrStat1Spec> {
        ClrParityErrorW::new(self, 13)
    }
    #[doc = "Bit 15 - Writing a '1' clears the CTRL_REG_ERROR bit"]
    #[inline(always)]
    #[must_use]
    pub fn clr_ctrl_reg_error(&mut self) -> ClrCtrlRegErrorW<McanerrErrStat1Spec> {
        ClrCtrlRegErrorW::new(self, 15)
    }
}
#[doc = "This register is accessed through the ECC aggregator via an internal serial bus. To access, the appropriate procedure must be first followed in the MCAN ECC Vector Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_err_stat1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_err_stat1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanerrErrStat1Spec;
impl crate::RegisterSpec for McanerrErrStat1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanerr_err_stat1::R`](R) reader structure"]
impl crate::Readable for McanerrErrStat1Spec {}
#[doc = "`write(|w| ..)` method takes [`mcanerr_err_stat1::W`](W) writer structure"]
impl crate::Writable for McanerrErrStat1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCANERR_ERR_STAT1 to value 0"]
impl crate::Resettable for McanerrErrStat1Spec {
    const RESET_VALUE: u32 = 0;
}
