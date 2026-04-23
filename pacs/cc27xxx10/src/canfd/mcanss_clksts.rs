#[doc = "Register `MCANSS_CLKSTS` reader"]
pub type R = crate::R<McanssClkstsSpec>;
#[doc = "Clock stop acknowledge status from MCAN IP\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClkstopAcksts {
    #[doc = "1: MCAN-SS may be clock gated by stopping both the CAN host and functional clocks."]
    Set = 1,
    #[doc = "0: No clock stop acknowledged."]
    Reset = 0,
}
impl From<ClkstopAcksts> for bool {
    #[inline(always)]
    fn from(variant: ClkstopAcksts) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLKSTOP_ACKSTS` reader - Clock stop acknowledge status from MCAN IP"]
pub type ClkstopAckstsR = crate::BitReader<ClkstopAcksts>;
impl ClkstopAckstsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ClkstopAcksts {
        match self.bits {
            true => ClkstopAcksts::Set,
            false => ClkstopAcksts::Reset,
        }
    }
    #[doc = "MCAN-SS may be clock gated by stopping both the CAN host and functional clocks."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == ClkstopAcksts::Set
    }
    #[doc = "No clock stop acknowledged."]
    #[inline(always)]
    pub fn is_reset(&self) -> bool {
        *self == ClkstopAcksts::Reset
    }
}
#[doc = "MCANSS clock stop HW override status bit. This bit indicates when the MCANSS_CLKCTL.STOPREQ bit has been cleared by HW when a clock-stop wake-up event via CAN RX activity is trigged.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopreqHwOvr {
    #[doc = "1: MCANSS_CLKCTL.STOPREQ bit has been cleared by HW."]
    Set = 1,
    #[doc = "0: MCANSS_CLKCTL.STOPREQ bit has not been cleared by HW."]
    Reset = 0,
}
impl From<StopreqHwOvr> for bool {
    #[inline(always)]
    fn from(variant: StopreqHwOvr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STOPREQ_HW_OVR` reader - MCANSS clock stop HW override status bit. This bit indicates when the MCANSS_CLKCTL.STOPREQ bit has been cleared by HW when a clock-stop wake-up event via CAN RX activity is trigged."]
pub type StopreqHwOvrR = crate::BitReader<StopreqHwOvr>;
impl StopreqHwOvrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> StopreqHwOvr {
        match self.bits {
            true => StopreqHwOvr::Set,
            false => StopreqHwOvr::Reset,
        }
    }
    #[doc = "MCANSS_CLKCTL.STOPREQ bit has been cleared by HW."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == StopreqHwOvr::Set
    }
    #[doc = "MCANSS_CLKCTL.STOPREQ bit has not been cleared by HW."]
    #[inline(always)]
    pub fn is_reset(&self) -> bool {
        *self == StopreqHwOvr::Reset
    }
}
impl R {
    #[doc = "Bit 0 - Clock stop acknowledge status from MCAN IP"]
    #[inline(always)]
    pub fn clkstop_acksts(&self) -> ClkstopAckstsR {
        ClkstopAckstsR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4 - MCANSS clock stop HW override status bit. This bit indicates when the MCANSS_CLKCTL.STOPREQ bit has been cleared by HW when a clock-stop wake-up event via CAN RX activity is trigged."]
    #[inline(always)]
    pub fn stopreq_hw_ovr(&self) -> StopreqHwOvrR {
        StopreqHwOvrR::new(((self.bits >> 4) & 1) != 0)
    }
}
#[doc = "MCANSS clock stop status register to indicate status of clock stop mechanism\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_clksts::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanssClkstsSpec;
impl crate::RegisterSpec for McanssClkstsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanss_clksts::R`](R) reader structure"]
impl crate::Readable for McanssClkstsSpec {}
#[doc = "`reset()` method sets MCANSS_CLKSTS to value 0"]
impl crate::Resettable for McanssClkstsSpec {
    const RESET_VALUE: u32 = 0;
}
