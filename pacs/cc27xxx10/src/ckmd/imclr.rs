#[doc = "Register `IMCLR` writer"]
pub type W = crate::W<ImclrSpec>;
#[doc = "Field `HFXTGOOD` writer - HFXT good indication. Indicates that HFXT started correctly. The frequency is not necessarily good enough for radio operation. This is only a one-time check at HFXT startup."]
pub type HfxtgoodW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HFXTFAULT` writer - HFXT fault indication. Indicates that HFXT did not start correctly, or its frequency is too low. HFXT will not recover from this fault and has to be restarted. This is only a one-time check at HFXT startup."]
pub type HfxtfaultW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HFXTAMPGOOD` writer - HFXT amplitude good indication."]
pub type HfxtampgoodW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TRACKREFLOSS` writer - Clock loss indication from the tracking loop. Indicates that the selected reference clock of the tracking loop is lost."]
pub type TrackreflossW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TRACKREFOOR` writer - Out-of-range indication from the tracking loop. Indicates that the selected reference clock frequency of the tracking loop is out-of-range."]
pub type TrackrefoorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADCCOMPUPD` writer - HFXT-ADC comparison update event. Indicates that the HFXT-ADC comparison is done."]
pub type AdccompupdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADCBIASUPD` writer - HFXT-ADC BIAS measurement update event. Indicates that the HFXT-ADC BIAS measurement is done."]
pub type AdcbiasupdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADCPEAKUPD` writer - HFXT-ADC PEAK measurement update event. Indicates that the HFXT-ADC PEAK measurement is done."]
pub type AdcpeakupdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TDCDONE` writer - TDC done event. Indicates that the TDC measurement is done."]
pub type TdcdoneW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LFINCUPD` writer - LFINC updated. Indicates that a new LFINC measurement value is available in LFCLKSTAT.LFINC."]
pub type LfincupdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LFCLKGOOD` writer - LF clock good. Indicates that the LF clock is good, according to the configuration in LFQUALCTL."]
pub type LfclkgoodW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LFCLKOOR` writer - LF clock period out-of-range. Indicates that a LF clock period was measured to be out-of-range, according to LFQUALCTL.MAXERR."]
pub type LfclkoorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LFCLKLOSS` writer - LF clock is lost. Indicates that no LF clock edge occured for ~49us (~1.6 times nominal period). The system will automatically fall-back to generating LFTICK based on CLKULL, to avoid timing corruption. Note that this signal is NOT related to the analog LF clock-loss detector which can reset the device during STANDBY."]
pub type LfclklossW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PRELFEDGE` writer - Pre-LF clock edge detect. Indicates that a positive edge occured on the selected pre-LF clock CLKSEL.PRELFCLK' Can be used by software to confirm that a LF clock source is running and within the expected frequency, before selecting it as the main LF clock source."]
pub type PrelfedgeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AMPCTRLATTARG` writer - HFXT Amplitude compensation - controls at target Indicates that the control values configured in HFXTTARG or HFXTDYN are reached. Applies to Q1CAP, Q2CAP and IREF."]
pub type AmpctrlattargW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AMPSETTLED` writer - HFXT Amplitude compensation - settled Indicates that the amplitude compensation FSM has reached the SETTLED or TCXOMODE state, and the controls configured in HFXTTARG or HFXTDYN are reached."]
pub type AmpsettledW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LFGEARRSTRT` writer - LFINC filter gearing restart. Indicates that the LFINC filter restarted gearing. Subsequent LFINC estimates may have higher variation."]
pub type LfgearrstrtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LFTICK` writer - 32kHz TICK to RTC and WDT. Either derived from selected LFCLK or generated from CLKULL in absence of LFCLK."]
pub type LftickW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TRACKREFAFOOR` writer - Out-of-range indication from the AFOSC tracking loop. Indicates that the reference clock frequency of AFOSC tracking loop is out-of-range."]
pub type TrackrefafoorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AFOSCGOOD` writer - AFOSC good indication."]
pub type AfoscgoodW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SYSUNDERCLOCKED` writer - Indicates system frequency has been lowered. It will be set only if HFTRACKCTL.UNDERCLK is appropriately configured and HFOSC tracking loop is not running."]
pub type SysunderclockedW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LFGEARRSTRTLIM` writer - Indicates that the LFINC filter gearing mechanism has restarted more than LFINCCTL2.GEARRSTRTLIM"]
pub type LfgearrstrtlimW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HFOSCSETTLED` writer - Indicates that HFOSC has settled, based on LOOPCFG.SETTLED_TARGET and LOOPCFG1.SETTLEIRQ"]
pub type HfoscsettledW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - HFXT good indication. Indicates that HFXT started correctly. The frequency is not necessarily good enough for radio operation. This is only a one-time check at HFXT startup."]
    #[inline(always)]
    #[must_use]
    pub fn hfxtgood(&mut self) -> HfxtgoodW<ImclrSpec> {
        HfxtgoodW::new(self, 0)
    }
    #[doc = "Bit 1 - HFXT fault indication. Indicates that HFXT did not start correctly, or its frequency is too low. HFXT will not recover from this fault and has to be restarted. This is only a one-time check at HFXT startup."]
    #[inline(always)]
    #[must_use]
    pub fn hfxtfault(&mut self) -> HfxtfaultW<ImclrSpec> {
        HfxtfaultW::new(self, 1)
    }
    #[doc = "Bit 2 - HFXT amplitude good indication."]
    #[inline(always)]
    #[must_use]
    pub fn hfxtampgood(&mut self) -> HfxtampgoodW<ImclrSpec> {
        HfxtampgoodW::new(self, 2)
    }
    #[doc = "Bit 3 - Clock loss indication from the tracking loop. Indicates that the selected reference clock of the tracking loop is lost."]
    #[inline(always)]
    #[must_use]
    pub fn trackrefloss(&mut self) -> TrackreflossW<ImclrSpec> {
        TrackreflossW::new(self, 3)
    }
    #[doc = "Bit 4 - Out-of-range indication from the tracking loop. Indicates that the selected reference clock frequency of the tracking loop is out-of-range."]
    #[inline(always)]
    #[must_use]
    pub fn trackrefoor(&mut self) -> TrackrefoorW<ImclrSpec> {
        TrackrefoorW::new(self, 4)
    }
    #[doc = "Bit 5 - HFXT-ADC comparison update event. Indicates that the HFXT-ADC comparison is done."]
    #[inline(always)]
    #[must_use]
    pub fn adccompupd(&mut self) -> AdccompupdW<ImclrSpec> {
        AdccompupdW::new(self, 5)
    }
    #[doc = "Bit 6 - HFXT-ADC BIAS measurement update event. Indicates that the HFXT-ADC BIAS measurement is done."]
    #[inline(always)]
    #[must_use]
    pub fn adcbiasupd(&mut self) -> AdcbiasupdW<ImclrSpec> {
        AdcbiasupdW::new(self, 6)
    }
    #[doc = "Bit 7 - HFXT-ADC PEAK measurement update event. Indicates that the HFXT-ADC PEAK measurement is done."]
    #[inline(always)]
    #[must_use]
    pub fn adcpeakupd(&mut self) -> AdcpeakupdW<ImclrSpec> {
        AdcpeakupdW::new(self, 7)
    }
    #[doc = "Bit 8 - TDC done event. Indicates that the TDC measurement is done."]
    #[inline(always)]
    #[must_use]
    pub fn tdcdone(&mut self) -> TdcdoneW<ImclrSpec> {
        TdcdoneW::new(self, 8)
    }
    #[doc = "Bit 9 - LFINC updated. Indicates that a new LFINC measurement value is available in LFCLKSTAT.LFINC."]
    #[inline(always)]
    #[must_use]
    pub fn lfincupd(&mut self) -> LfincupdW<ImclrSpec> {
        LfincupdW::new(self, 9)
    }
    #[doc = "Bit 10 - LF clock good. Indicates that the LF clock is good, according to the configuration in LFQUALCTL."]
    #[inline(always)]
    #[must_use]
    pub fn lfclkgood(&mut self) -> LfclkgoodW<ImclrSpec> {
        LfclkgoodW::new(self, 10)
    }
    #[doc = "Bit 11 - LF clock period out-of-range. Indicates that a LF clock period was measured to be out-of-range, according to LFQUALCTL.MAXERR."]
    #[inline(always)]
    #[must_use]
    pub fn lfclkoor(&mut self) -> LfclkoorW<ImclrSpec> {
        LfclkoorW::new(self, 11)
    }
    #[doc = "Bit 12 - LF clock is lost. Indicates that no LF clock edge occured for ~49us (~1.6 times nominal period). The system will automatically fall-back to generating LFTICK based on CLKULL, to avoid timing corruption. Note that this signal is NOT related to the analog LF clock-loss detector which can reset the device during STANDBY."]
    #[inline(always)]
    #[must_use]
    pub fn lfclkloss(&mut self) -> LfclklossW<ImclrSpec> {
        LfclklossW::new(self, 12)
    }
    #[doc = "Bit 13 - Pre-LF clock edge detect. Indicates that a positive edge occured on the selected pre-LF clock CLKSEL.PRELFCLK' Can be used by software to confirm that a LF clock source is running and within the expected frequency, before selecting it as the main LF clock source."]
    #[inline(always)]
    #[must_use]
    pub fn prelfedge(&mut self) -> PrelfedgeW<ImclrSpec> {
        PrelfedgeW::new(self, 13)
    }
    #[doc = "Bit 14 - HFXT Amplitude compensation - controls at target Indicates that the control values configured in HFXTTARG or HFXTDYN are reached. Applies to Q1CAP, Q2CAP and IREF."]
    #[inline(always)]
    #[must_use]
    pub fn ampctrlattarg(&mut self) -> AmpctrlattargW<ImclrSpec> {
        AmpctrlattargW::new(self, 14)
    }
    #[doc = "Bit 15 - HFXT Amplitude compensation - settled Indicates that the amplitude compensation FSM has reached the SETTLED or TCXOMODE state, and the controls configured in HFXTTARG or HFXTDYN are reached."]
    #[inline(always)]
    #[must_use]
    pub fn ampsettled(&mut self) -> AmpsettledW<ImclrSpec> {
        AmpsettledW::new(self, 15)
    }
    #[doc = "Bit 16 - LFINC filter gearing restart. Indicates that the LFINC filter restarted gearing. Subsequent LFINC estimates may have higher variation."]
    #[inline(always)]
    #[must_use]
    pub fn lfgearrstrt(&mut self) -> LfgearrstrtW<ImclrSpec> {
        LfgearrstrtW::new(self, 16)
    }
    #[doc = "Bit 17 - 32kHz TICK to RTC and WDT. Either derived from selected LFCLK or generated from CLKULL in absence of LFCLK."]
    #[inline(always)]
    #[must_use]
    pub fn lftick(&mut self) -> LftickW<ImclrSpec> {
        LftickW::new(self, 17)
    }
    #[doc = "Bit 18 - Out-of-range indication from the AFOSC tracking loop. Indicates that the reference clock frequency of AFOSC tracking loop is out-of-range."]
    #[inline(always)]
    #[must_use]
    pub fn trackrefafoor(&mut self) -> TrackrefafoorW<ImclrSpec> {
        TrackrefafoorW::new(self, 18)
    }
    #[doc = "Bit 19 - AFOSC good indication."]
    #[inline(always)]
    #[must_use]
    pub fn afoscgood(&mut self) -> AfoscgoodW<ImclrSpec> {
        AfoscgoodW::new(self, 19)
    }
    #[doc = "Bit 20 - Indicates system frequency has been lowered. It will be set only if HFTRACKCTL.UNDERCLK is appropriately configured and HFOSC tracking loop is not running."]
    #[inline(always)]
    #[must_use]
    pub fn sysunderclocked(&mut self) -> SysunderclockedW<ImclrSpec> {
        SysunderclockedW::new(self, 20)
    }
    #[doc = "Bit 22 - Indicates that the LFINC filter gearing mechanism has restarted more than LFINCCTL2.GEARRSTRTLIM"]
    #[inline(always)]
    #[must_use]
    pub fn lfgearrstrtlim(&mut self) -> LfgearrstrtlimW<ImclrSpec> {
        LfgearrstrtlimW::new(self, 22)
    }
    #[doc = "Bit 23 - Indicates that HFOSC has settled, based on LOOPCFG.SETTLED_TARGET and LOOPCFG1.SETTLEIRQ"]
    #[inline(always)]
    #[must_use]
    pub fn hfoscsettled(&mut self) -> HfoscsettledW<ImclrSpec> {
        HfoscsettledW::new(self, 23)
    }
}
#[doc = "Interrupt mask clear register. Writing a 1 to a bit in this register will clear the corresponding IMASK bit.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imclr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ImclrSpec;
impl crate::RegisterSpec for ImclrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`imclr::W`](W) writer structure"]
impl crate::Writable for ImclrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IMCLR to value 0"]
impl crate::Resettable for ImclrSpec {
    const RESET_VALUE: u32 = 0;
}
