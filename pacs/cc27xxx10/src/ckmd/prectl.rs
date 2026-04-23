#[doc = "Register `PRECTL` reader"]
pub type R = crate::R<PrectlSpec>;
#[doc = "Register `PRECTL` writer"]
pub type W = crate::W<PrectlSpec>;
#[doc = "Prescaler event source. Select an event from the asynchronous AUX event bus to connect to the prescaler input. Configure only while RESET_N is 0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Src {
    #[doc = "23: Audio frequency on-chip oscillator"]
    Afosc = 23,
    #[doc = "22: High frequency crystal oscillator"]
    Hfxt = 22,
    #[doc = "21: High frequency on-chip oscillator"]
    Hfosc = 21,
    #[doc = "20: Digital testbus bit 15"]
    Dtb15 = 20,
    #[doc = "19: Digital testbus bit 14"]
    Dtb14 = 19,
    #[doc = "18: Digital testbus bit 13"]
    Dtb13 = 18,
    #[doc = "17: Digital testbus bit 12"]
    Dtb12 = 17,
    #[doc = "16: Digital testbus bit 11"]
    Dtb11 = 16,
    #[doc = "15: Digital testbus bit 10"]
    Dtb10 = 15,
    #[doc = "14: Digital testbus bit 9"]
    Dtb9 = 14,
    #[doc = "13: Digital testbus bit 8"]
    Dtb8 = 13,
    #[doc = "12: Digital testbus bit 7"]
    Dtb7 = 12,
    #[doc = "11: Digital testbus bit 6"]
    Dtb6 = 11,
    #[doc = "10: Digital testbus bit 5"]
    Dtb5 = 10,
    #[doc = "9: Digital testbus bit 4"]
    Dtb4 = 9,
    #[doc = "8: Digital testbus bit 3"]
    Dtb3 = 8,
    #[doc = "7: Digital testbus bit 2"]
    Dtb2 = 7,
    #[doc = "6: Digital testbus bit 1"]
    Dtb1 = 6,
    #[doc = "5: Digital testbus bit 0"]
    Dtb0 = 5,
    #[doc = "4: General purpose input signal"]
    Gpi = 4,
    #[doc = "3: Delayed version of selected LFCLK"]
    LfclkDly = 3,
    #[doc = "2: Low frequency crystal oscillator"]
    Lfxt = 2,
    #[doc = "1: Low frequency on-chip oscillator"]
    Lfosc = 1,
    #[doc = "0: LFTICK signal going to the RTC"]
    Lftick = 0,
}
impl From<Src> for u8 {
    #[inline(always)]
    fn from(variant: Src) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Src {
    type Ux = u8;
}
impl crate::IsEnum for Src {}
#[doc = "Field `SRC` reader - Prescaler event source. Select an event from the asynchronous AUX event bus to connect to the prescaler input. Configure only while RESET_N is 0."]
pub type SrcR = crate::FieldReader<Src>;
impl SrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Src> {
        match self.bits {
            23 => Some(Src::Afosc),
            22 => Some(Src::Hfxt),
            21 => Some(Src::Hfosc),
            20 => Some(Src::Dtb15),
            19 => Some(Src::Dtb14),
            18 => Some(Src::Dtb13),
            17 => Some(Src::Dtb12),
            16 => Some(Src::Dtb11),
            15 => Some(Src::Dtb10),
            14 => Some(Src::Dtb9),
            13 => Some(Src::Dtb8),
            12 => Some(Src::Dtb7),
            11 => Some(Src::Dtb6),
            10 => Some(Src::Dtb5),
            9 => Some(Src::Dtb4),
            8 => Some(Src::Dtb3),
            7 => Some(Src::Dtb2),
            6 => Some(Src::Dtb1),
            5 => Some(Src::Dtb0),
            4 => Some(Src::Gpi),
            3 => Some(Src::LfclkDly),
            2 => Some(Src::Lfxt),
            1 => Some(Src::Lfosc),
            0 => Some(Src::Lftick),
            _ => None,
        }
    }
    #[doc = "Audio frequency on-chip oscillator"]
    #[inline(always)]
    pub fn is_afosc(&self) -> bool {
        *self == Src::Afosc
    }
    #[doc = "High frequency crystal oscillator"]
    #[inline(always)]
    pub fn is_hfxt(&self) -> bool {
        *self == Src::Hfxt
    }
    #[doc = "High frequency on-chip oscillator"]
    #[inline(always)]
    pub fn is_hfosc(&self) -> bool {
        *self == Src::Hfosc
    }
    #[doc = "Digital testbus bit 15"]
    #[inline(always)]
    pub fn is_dtb15(&self) -> bool {
        *self == Src::Dtb15
    }
    #[doc = "Digital testbus bit 14"]
    #[inline(always)]
    pub fn is_dtb14(&self) -> bool {
        *self == Src::Dtb14
    }
    #[doc = "Digital testbus bit 13"]
    #[inline(always)]
    pub fn is_dtb13(&self) -> bool {
        *self == Src::Dtb13
    }
    #[doc = "Digital testbus bit 12"]
    #[inline(always)]
    pub fn is_dtb12(&self) -> bool {
        *self == Src::Dtb12
    }
    #[doc = "Digital testbus bit 11"]
    #[inline(always)]
    pub fn is_dtb11(&self) -> bool {
        *self == Src::Dtb11
    }
    #[doc = "Digital testbus bit 10"]
    #[inline(always)]
    pub fn is_dtb10(&self) -> bool {
        *self == Src::Dtb10
    }
    #[doc = "Digital testbus bit 9"]
    #[inline(always)]
    pub fn is_dtb9(&self) -> bool {
        *self == Src::Dtb9
    }
    #[doc = "Digital testbus bit 8"]
    #[inline(always)]
    pub fn is_dtb8(&self) -> bool {
        *self == Src::Dtb8
    }
    #[doc = "Digital testbus bit 7"]
    #[inline(always)]
    pub fn is_dtb7(&self) -> bool {
        *self == Src::Dtb7
    }
    #[doc = "Digital testbus bit 6"]
    #[inline(always)]
    pub fn is_dtb6(&self) -> bool {
        *self == Src::Dtb6
    }
    #[doc = "Digital testbus bit 5"]
    #[inline(always)]
    pub fn is_dtb5(&self) -> bool {
        *self == Src::Dtb5
    }
    #[doc = "Digital testbus bit 4"]
    #[inline(always)]
    pub fn is_dtb4(&self) -> bool {
        *self == Src::Dtb4
    }
    #[doc = "Digital testbus bit 3"]
    #[inline(always)]
    pub fn is_dtb3(&self) -> bool {
        *self == Src::Dtb3
    }
    #[doc = "Digital testbus bit 2"]
    #[inline(always)]
    pub fn is_dtb2(&self) -> bool {
        *self == Src::Dtb2
    }
    #[doc = "Digital testbus bit 1"]
    #[inline(always)]
    pub fn is_dtb1(&self) -> bool {
        *self == Src::Dtb1
    }
    #[doc = "Digital testbus bit 0"]
    #[inline(always)]
    pub fn is_dtb0(&self) -> bool {
        *self == Src::Dtb0
    }
    #[doc = "General purpose input signal"]
    #[inline(always)]
    pub fn is_gpi(&self) -> bool {
        *self == Src::Gpi
    }
    #[doc = "Delayed version of selected LFCLK"]
    #[inline(always)]
    pub fn is_lfclk_dly(&self) -> bool {
        *self == Src::LfclkDly
    }
    #[doc = "Low frequency crystal oscillator"]
    #[inline(always)]
    pub fn is_lfxt(&self) -> bool {
        *self == Src::Lfxt
    }
    #[doc = "Low frequency on-chip oscillator"]
    #[inline(always)]
    pub fn is_lfosc(&self) -> bool {
        *self == Src::Lfosc
    }
    #[doc = "LFTICK signal going to the RTC"]
    #[inline(always)]
    pub fn is_lftick(&self) -> bool {
        *self == Src::Lftick
    }
}
#[doc = "Field `SRC` writer - Prescaler event source. Select an event from the asynchronous AUX event bus to connect to the prescaler input. Configure only while RESET_N is 0."]
pub type SrcW<'a, REG> = crate::FieldWriter<'a, REG, 5, Src>;
impl<'a, REG> SrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Audio frequency on-chip oscillator"]
    #[inline(always)]
    pub fn afosc(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Afosc)
    }
    #[doc = "High frequency crystal oscillator"]
    #[inline(always)]
    pub fn hfxt(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Hfxt)
    }
    #[doc = "High frequency on-chip oscillator"]
    #[inline(always)]
    pub fn hfosc(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Hfosc)
    }
    #[doc = "Digital testbus bit 15"]
    #[inline(always)]
    pub fn dtb15(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb15)
    }
    #[doc = "Digital testbus bit 14"]
    #[inline(always)]
    pub fn dtb14(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb14)
    }
    #[doc = "Digital testbus bit 13"]
    #[inline(always)]
    pub fn dtb13(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb13)
    }
    #[doc = "Digital testbus bit 12"]
    #[inline(always)]
    pub fn dtb12(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb12)
    }
    #[doc = "Digital testbus bit 11"]
    #[inline(always)]
    pub fn dtb11(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb11)
    }
    #[doc = "Digital testbus bit 10"]
    #[inline(always)]
    pub fn dtb10(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb10)
    }
    #[doc = "Digital testbus bit 9"]
    #[inline(always)]
    pub fn dtb9(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb9)
    }
    #[doc = "Digital testbus bit 8"]
    #[inline(always)]
    pub fn dtb8(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb8)
    }
    #[doc = "Digital testbus bit 7"]
    #[inline(always)]
    pub fn dtb7(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb7)
    }
    #[doc = "Digital testbus bit 6"]
    #[inline(always)]
    pub fn dtb6(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb6)
    }
    #[doc = "Digital testbus bit 5"]
    #[inline(always)]
    pub fn dtb5(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb5)
    }
    #[doc = "Digital testbus bit 4"]
    #[inline(always)]
    pub fn dtb4(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb4)
    }
    #[doc = "Digital testbus bit 3"]
    #[inline(always)]
    pub fn dtb3(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb3)
    }
    #[doc = "Digital testbus bit 2"]
    #[inline(always)]
    pub fn dtb2(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb2)
    }
    #[doc = "Digital testbus bit 1"]
    #[inline(always)]
    pub fn dtb1(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb1)
    }
    #[doc = "Digital testbus bit 0"]
    #[inline(always)]
    pub fn dtb0(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb0)
    }
    #[doc = "General purpose input signal"]
    #[inline(always)]
    pub fn gpi(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Gpi)
    }
    #[doc = "Delayed version of selected LFCLK"]
    #[inline(always)]
    pub fn lfclk_dly(self) -> &'a mut crate::W<REG> {
        self.variant(Src::LfclkDly)
    }
    #[doc = "Low frequency crystal oscillator"]
    #[inline(always)]
    pub fn lfxt(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Lfxt)
    }
    #[doc = "Low frequency on-chip oscillator"]
    #[inline(always)]
    pub fn lfosc(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Lfosc)
    }
    #[doc = "LFTICK signal going to the RTC"]
    #[inline(always)]
    pub fn lftick(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Lftick)
    }
}
#[doc = "Prescaler ratio. This controls how often the TDC_PRE event is generated by the prescaler.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ratio {
    #[doc = "1: Prescaler divides input by 64. AUX_TDC_PRE event has a rising edge for every 64 rising edges of the input. AUX_TDC_PRE event toggles on every 32nd rising edge of the input."]
    Div64 = 1,
    #[doc = "0: Prescaler divides input by 16. AUX_TDC_PRE event has a rising edge for every 16 rising edges of the input. AUX_TDC_PRE event toggles on every 8th rising edge of the input."]
    Div16 = 0,
}
impl From<Ratio> for bool {
    #[inline(always)]
    fn from(variant: Ratio) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RATIO` reader - Prescaler ratio. This controls how often the TDC_PRE event is generated by the prescaler."]
pub type RatioR = crate::BitReader<Ratio>;
impl RatioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ratio {
        match self.bits {
            true => Ratio::Div64,
            false => Ratio::Div16,
        }
    }
    #[doc = "Prescaler divides input by 64. AUX_TDC_PRE event has a rising edge for every 64 rising edges of the input. AUX_TDC_PRE event toggles on every 32nd rising edge of the input."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Ratio::Div64
    }
    #[doc = "Prescaler divides input by 16. AUX_TDC_PRE event has a rising edge for every 16 rising edges of the input. AUX_TDC_PRE event toggles on every 8th rising edge of the input."]
    #[inline(always)]
    pub fn is_div16(&self) -> bool {
        *self == Ratio::Div16
    }
}
#[doc = "Field `RATIO` writer - Prescaler ratio. This controls how often the TDC_PRE event is generated by the prescaler."]
pub type RatioW<'a, REG> = crate::BitWriter<'a, REG, Ratio>;
impl<'a, REG> RatioW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Prescaler divides input by 64. AUX_TDC_PRE event has a rising edge for every 64 rising edges of the input. AUX_TDC_PRE event toggles on every 32nd rising edge of the input."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div64)
    }
    #[doc = "Prescaler divides input by 16. AUX_TDC_PRE event has a rising edge for every 16 rising edges of the input. AUX_TDC_PRE event toggles on every 8th rising edge of the input."]
    #[inline(always)]
    pub fn div16(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div16)
    }
}
#[doc = "Field `RESET_N` reader - Prescaler reset. 0: Reset prescaler. 1: Release reset of prescaler. AUX_TDC_PRE event becomes 0 when you reset the prescaler."]
pub type ResetNR = crate::BitReader;
#[doc = "Field `RESET_N` writer - Prescaler reset. 0: Reset prescaler. 1: Release reset of prescaler. AUX_TDC_PRE event becomes 0 when you reset the prescaler."]
pub type ResetNW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - Prescaler event source. Select an event from the asynchronous AUX event bus to connect to the prescaler input. Configure only while RESET_N is 0."]
    #[inline(always)]
    pub fn src(&self) -> SrcR {
        SrcR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 6 - Prescaler ratio. This controls how often the TDC_PRE event is generated by the prescaler."]
    #[inline(always)]
    pub fn ratio(&self) -> RatioR {
        RatioR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Prescaler reset. 0: Reset prescaler. 1: Release reset of prescaler. AUX_TDC_PRE event becomes 0 when you reset the prescaler."]
    #[inline(always)]
    pub fn reset_n(&self) -> ResetNR {
        ResetNR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - Prescaler event source. Select an event from the asynchronous AUX event bus to connect to the prescaler input. Configure only while RESET_N is 0."]
    #[inline(always)]
    #[must_use]
    pub fn src(&mut self) -> SrcW<PrectlSpec> {
        SrcW::new(self, 0)
    }
    #[doc = "Bit 6 - Prescaler ratio. This controls how often the TDC_PRE event is generated by the prescaler."]
    #[inline(always)]
    #[must_use]
    pub fn ratio(&mut self) -> RatioW<PrectlSpec> {
        RatioW::new(self, 6)
    }
    #[doc = "Bit 7 - Prescaler reset. 0: Reset prescaler. 1: Release reset of prescaler. AUX_TDC_PRE event becomes 0 when you reset the prescaler."]
    #[inline(always)]
    #[must_use]
    pub fn reset_n(&mut self) -> ResetNW<PrectlSpec> {
        ResetNW::new(self, 7)
    }
}
#[doc = "Prescaler Control The prescaler can be used to count events that are faster than the bus rate. It can be used to: - count pulses on a specified event from the asynchronous event bus. - prescale a specified event from the asynchronous event bus. To use the prescaler output as an event source in TDC measurements you must set both TRIGSRC.START_SRC and TRIGSRC.STOP_SRC to TDC_PRE. It is recommended to use the prescaler when the signal frequency to measure exceeds 1/10th of the bus rate.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`prectl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`prectl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PrectlSpec;
impl crate::RegisterSpec for PrectlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`prectl::R`](R) reader structure"]
impl crate::Readable for PrectlSpec {}
#[doc = "`write(|w| ..)` method takes [`prectl::W`](W) writer structure"]
impl crate::Writable for PrectlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PRECTL to value 0"]
impl crate::Resettable for PrectlSpec {
    const RESET_VALUE: u32 = 0;
}
