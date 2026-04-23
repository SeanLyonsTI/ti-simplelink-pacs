#[doc = "Register `MCANSS_CLKCTL` reader"]
pub type R = crate::R<McanssClkctlSpec>;
#[doc = "Register `MCANSS_CLKCTL` writer"]
pub type W = crate::W<McanssClkctlSpec>;
#[doc = "This bit is used to enable/disable MCAN clock (both host clock and functional clock) gating request. Note: This bit can be reset by HW by Clock-Stop Wake-up via CAN RX Activity. See spec for more details.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopreq {
    #[doc = "1: Enable MCAN-SS clock stop request"]
    Enable = 1,
    #[doc = "0: Disable MCAN-SS clock stop request"]
    Disable = 0,
}
impl From<Stopreq> for bool {
    #[inline(always)]
    fn from(variant: Stopreq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STOPREQ` reader - This bit is used to enable/disable MCAN clock (both host clock and functional clock) gating request. Note: This bit can be reset by HW by Clock-Stop Wake-up via CAN RX Activity. See spec for more details."]
pub type StopreqR = crate::BitReader<Stopreq>;
impl StopreqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stopreq {
        match self.bits {
            true => Stopreq::Enable,
            false => Stopreq::Disable,
        }
    }
    #[doc = "Enable MCAN-SS clock stop request"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Stopreq::Enable
    }
    #[doc = "Disable MCAN-SS clock stop request"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Stopreq::Disable
    }
}
#[doc = "Field `STOPREQ` writer - This bit is used to enable/disable MCAN clock (both host clock and functional clock) gating request. Note: This bit can be reset by HW by Clock-Stop Wake-up via CAN RX Activity. See spec for more details."]
pub type StopreqW<'a, REG> = crate::BitWriter<'a, REG, Stopreq>;
impl<'a, REG> StopreqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable MCAN-SS clock stop request"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Stopreq::Enable)
    }
    #[doc = "Disable MCAN-SS clock stop request"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Stopreq::Disable)
    }
}
#[doc = "This bit contols enabling or disabling the MCAN IP clock stop wakeup interrupt (when MCANSS_CTRL.WAKEUPREQEN wakeup request is enabled to wakeup MCAN IP upon CAN RXD activity)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WakeupIntEn {
    #[doc = "1: Enable MCAN IP clock stop wakeup interrupt"]
    Enable = 1,
    #[doc = "0: Disable MCAN IP clock stop wakeup interrupt"]
    Disable = 0,
}
impl From<WakeupIntEn> for bool {
    #[inline(always)]
    fn from(variant: WakeupIntEn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WAKEUP_INT_EN` reader - This bit contols enabling or disabling the MCAN IP clock stop wakeup interrupt (when MCANSS_CTRL.WAKEUPREQEN wakeup request is enabled to wakeup MCAN IP upon CAN RXD activity)"]
pub type WakeupIntEnR = crate::BitReader<WakeupIntEn>;
impl WakeupIntEnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WakeupIntEn {
        match self.bits {
            true => WakeupIntEn::Enable,
            false => WakeupIntEn::Disable,
        }
    }
    #[doc = "Enable MCAN IP clock stop wakeup interrupt"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == WakeupIntEn::Enable
    }
    #[doc = "Disable MCAN IP clock stop wakeup interrupt"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == WakeupIntEn::Disable
    }
}
#[doc = "Field `WAKEUP_INT_EN` writer - This bit contols enabling or disabling the MCAN IP clock stop wakeup interrupt (when MCANSS_CTRL.WAKEUPREQEN wakeup request is enabled to wakeup MCAN IP upon CAN RXD activity)"]
pub type WakeupIntEnW<'a, REG> = crate::BitWriter<'a, REG, WakeupIntEn>;
impl<'a, REG> WakeupIntEnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable MCAN IP clock stop wakeup interrupt"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(WakeupIntEn::Enable)
    }
    #[doc = "Disable MCAN IP clock stop wakeup interrupt"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(WakeupIntEn::Disable)
    }
}
#[doc = "Setting this bit enables the glitch filter on MCAN RXD input, which wakes up the MCAN controller to exit clock gating.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WkupGltfltEn {
    #[doc = "1: Enable glitch filter enable on RXD input when MCAN is in clock stop mode (waiting for event on RXD input for clock stop wakeup)."]
    Enable = 1,
    #[doc = "0: Disable glitch filter enable on RXD input when MCAN is in clock stop mode (waiting for event on RXD input for clock stop wakeup)."]
    Disable = 0,
}
impl From<WkupGltfltEn> for bool {
    #[inline(always)]
    fn from(variant: WkupGltfltEn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WKUP_GLTFLT_EN` reader - Setting this bit enables the glitch filter on MCAN RXD input, which wakes up the MCAN controller to exit clock gating."]
pub type WkupGltfltEnR = crate::BitReader<WkupGltfltEn>;
impl WkupGltfltEnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WkupGltfltEn {
        match self.bits {
            true => WkupGltfltEn::Enable,
            false => WkupGltfltEn::Disable,
        }
    }
    #[doc = "Enable glitch filter enable on RXD input when MCAN is in clock stop mode (waiting for event on RXD input for clock stop wakeup)."]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == WkupGltfltEn::Enable
    }
    #[doc = "Disable glitch filter enable on RXD input when MCAN is in clock stop mode (waiting for event on RXD input for clock stop wakeup)."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == WkupGltfltEn::Disable
    }
}
#[doc = "Field `WKUP_GLTFLT_EN` writer - Setting this bit enables the glitch filter on MCAN RXD input, which wakes up the MCAN controller to exit clock gating."]
pub type WkupGltfltEnW<'a, REG> = crate::BitWriter<'a, REG, WkupGltfltEn>;
impl<'a, REG> WkupGltfltEnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable glitch filter enable on RXD input when MCAN is in clock stop mode (waiting for event on RXD input for clock stop wakeup)."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(WkupGltfltEn::Enable)
    }
    #[doc = "Disable glitch filter enable on RXD input when MCAN is in clock stop mode (waiting for event on RXD input for clock stop wakeup)."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(WkupGltfltEn::Disable)
    }
}
impl R {
    #[doc = "Bit 0 - This bit is used to enable/disable MCAN clock (both host clock and functional clock) gating request. Note: This bit can be reset by HW by Clock-Stop Wake-up via CAN RX Activity. See spec for more details."]
    #[inline(always)]
    pub fn stopreq(&self) -> StopreqR {
        StopreqR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4 - This bit contols enabling or disabling the MCAN IP clock stop wakeup interrupt (when MCANSS_CTRL.WAKEUPREQEN wakeup request is enabled to wakeup MCAN IP upon CAN RXD activity)"]
    #[inline(always)]
    pub fn wakeup_int_en(&self) -> WakeupIntEnR {
        WakeupIntEnR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 8 - Setting this bit enables the glitch filter on MCAN RXD input, which wakes up the MCAN controller to exit clock gating."]
    #[inline(always)]
    pub fn wkup_gltflt_en(&self) -> WkupGltfltEnR {
        WkupGltfltEnR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - This bit is used to enable/disable MCAN clock (both host clock and functional clock) gating request. Note: This bit can be reset by HW by Clock-Stop Wake-up via CAN RX Activity. See spec for more details."]
    #[inline(always)]
    #[must_use]
    pub fn stopreq(&mut self) -> StopreqW<McanssClkctlSpec> {
        StopreqW::new(self, 0)
    }
    #[doc = "Bit 4 - This bit contols enabling or disabling the MCAN IP clock stop wakeup interrupt (when MCANSS_CTRL.WAKEUPREQEN wakeup request is enabled to wakeup MCAN IP upon CAN RXD activity)"]
    #[inline(always)]
    #[must_use]
    pub fn wakeup_int_en(&mut self) -> WakeupIntEnW<McanssClkctlSpec> {
        WakeupIntEnW::new(self, 4)
    }
    #[doc = "Bit 8 - Setting this bit enables the glitch filter on MCAN RXD input, which wakes up the MCAN controller to exit clock gating."]
    #[inline(always)]
    #[must_use]
    pub fn wkup_gltflt_en(&mut self) -> WkupGltfltEnW<McanssClkctlSpec> {
        WkupGltfltEnW::new(self, 8)
    }
}
#[doc = "MCANSS clock stop control MMR.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_clkctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_clkctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanssClkctlSpec;
impl crate::RegisterSpec for McanssClkctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanss_clkctl::R`](R) reader structure"]
impl crate::Readable for McanssClkctlSpec {}
#[doc = "`write(|w| ..)` method takes [`mcanss_clkctl::W`](W) writer structure"]
impl crate::Writable for McanssClkctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCANSS_CLKCTL to value 0"]
impl crate::Resettable for McanssClkctlSpec {
    const RESET_VALUE: u32 = 0;
}
