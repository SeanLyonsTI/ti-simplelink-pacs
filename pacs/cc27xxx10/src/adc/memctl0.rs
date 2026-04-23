#[doc = "Register `MEMCTL0` reader"]
pub type R = crate::R<Memctl0Spec>;
#[doc = "Register `MEMCTL0` writer"]
pub type W = crate::W<Memctl0Spec>;
#[doc = "Input channel select.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Chansel {
    #[doc = "15: Selects channel 15"]
    Chan15 = 15,
    #[doc = "14: Selects channel 14"]
    Chan14 = 14,
    #[doc = "13: Selects channel 13"]
    Chan13 = 13,
    #[doc = "12: Selects channel 12"]
    Chan12 = 12,
    #[doc = "11: Selects channel 11"]
    Chan11 = 11,
    #[doc = "10: Selects channel 10"]
    Chan10 = 10,
    #[doc = "9: Selects channel 9"]
    Chan9 = 9,
    #[doc = "8: Selects channel 8"]
    Chan8 = 8,
    #[doc = "7: Selects channel 7"]
    Chan7 = 7,
    #[doc = "6: Selects channel 6"]
    Chan6 = 6,
    #[doc = "5: Selects channel 5"]
    Chan5 = 5,
    #[doc = "4: Selects channel 4"]
    Chan4 = 4,
    #[doc = "3: Selects channel 3"]
    Chan3 = 3,
    #[doc = "2: Selects channel 2"]
    Chan2 = 2,
    #[doc = "1: Selects channel 1"]
    Chan1 = 1,
    #[doc = "0: Selects channel 0"]
    Chan0 = 0,
}
impl From<Chansel> for u8 {
    #[inline(always)]
    fn from(variant: Chansel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Chansel {
    type Ux = u8;
}
impl crate::IsEnum for Chansel {}
#[doc = "Field `CHANSEL` reader - Input channel select."]
pub type ChanselR = crate::FieldReader<Chansel>;
impl ChanselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Chansel> {
        match self.bits {
            15 => Some(Chansel::Chan15),
            14 => Some(Chansel::Chan14),
            13 => Some(Chansel::Chan13),
            12 => Some(Chansel::Chan12),
            11 => Some(Chansel::Chan11),
            10 => Some(Chansel::Chan10),
            9 => Some(Chansel::Chan9),
            8 => Some(Chansel::Chan8),
            7 => Some(Chansel::Chan7),
            6 => Some(Chansel::Chan6),
            5 => Some(Chansel::Chan5),
            4 => Some(Chansel::Chan4),
            3 => Some(Chansel::Chan3),
            2 => Some(Chansel::Chan2),
            1 => Some(Chansel::Chan1),
            0 => Some(Chansel::Chan0),
            _ => None,
        }
    }
    #[doc = "Selects channel 15"]
    #[inline(always)]
    pub fn is_chan_15(&self) -> bool {
        *self == Chansel::Chan15
    }
    #[doc = "Selects channel 14"]
    #[inline(always)]
    pub fn is_chan_14(&self) -> bool {
        *self == Chansel::Chan14
    }
    #[doc = "Selects channel 13"]
    #[inline(always)]
    pub fn is_chan_13(&self) -> bool {
        *self == Chansel::Chan13
    }
    #[doc = "Selects channel 12"]
    #[inline(always)]
    pub fn is_chan_12(&self) -> bool {
        *self == Chansel::Chan12
    }
    #[doc = "Selects channel 11"]
    #[inline(always)]
    pub fn is_chan_11(&self) -> bool {
        *self == Chansel::Chan11
    }
    #[doc = "Selects channel 10"]
    #[inline(always)]
    pub fn is_chan_10(&self) -> bool {
        *self == Chansel::Chan10
    }
    #[doc = "Selects channel 9"]
    #[inline(always)]
    pub fn is_chan_9(&self) -> bool {
        *self == Chansel::Chan9
    }
    #[doc = "Selects channel 8"]
    #[inline(always)]
    pub fn is_chan_8(&self) -> bool {
        *self == Chansel::Chan8
    }
    #[doc = "Selects channel 7"]
    #[inline(always)]
    pub fn is_chan_7(&self) -> bool {
        *self == Chansel::Chan7
    }
    #[doc = "Selects channel 6"]
    #[inline(always)]
    pub fn is_chan_6(&self) -> bool {
        *self == Chansel::Chan6
    }
    #[doc = "Selects channel 5"]
    #[inline(always)]
    pub fn is_chan_5(&self) -> bool {
        *self == Chansel::Chan5
    }
    #[doc = "Selects channel 4"]
    #[inline(always)]
    pub fn is_chan_4(&self) -> bool {
        *self == Chansel::Chan4
    }
    #[doc = "Selects channel 3"]
    #[inline(always)]
    pub fn is_chan_3(&self) -> bool {
        *self == Chansel::Chan3
    }
    #[doc = "Selects channel 2"]
    #[inline(always)]
    pub fn is_chan_2(&self) -> bool {
        *self == Chansel::Chan2
    }
    #[doc = "Selects channel 1"]
    #[inline(always)]
    pub fn is_chan_1(&self) -> bool {
        *self == Chansel::Chan1
    }
    #[doc = "Selects channel 0"]
    #[inline(always)]
    pub fn is_chan_0(&self) -> bool {
        *self == Chansel::Chan0
    }
}
#[doc = "Field `CHANSEL` writer - Input channel select."]
pub type ChanselW<'a, REG> = crate::FieldWriter<'a, REG, 5, Chansel>;
impl<'a, REG> ChanselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects channel 15"]
    #[inline(always)]
    pub fn chan_15(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan15)
    }
    #[doc = "Selects channel 14"]
    #[inline(always)]
    pub fn chan_14(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan14)
    }
    #[doc = "Selects channel 13"]
    #[inline(always)]
    pub fn chan_13(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan13)
    }
    #[doc = "Selects channel 12"]
    #[inline(always)]
    pub fn chan_12(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan12)
    }
    #[doc = "Selects channel 11"]
    #[inline(always)]
    pub fn chan_11(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan11)
    }
    #[doc = "Selects channel 10"]
    #[inline(always)]
    pub fn chan_10(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan10)
    }
    #[doc = "Selects channel 9"]
    #[inline(always)]
    pub fn chan_9(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan9)
    }
    #[doc = "Selects channel 8"]
    #[inline(always)]
    pub fn chan_8(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan8)
    }
    #[doc = "Selects channel 7"]
    #[inline(always)]
    pub fn chan_7(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan7)
    }
    #[doc = "Selects channel 6"]
    #[inline(always)]
    pub fn chan_6(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan6)
    }
    #[doc = "Selects channel 5"]
    #[inline(always)]
    pub fn chan_5(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan5)
    }
    #[doc = "Selects channel 4"]
    #[inline(always)]
    pub fn chan_4(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan4)
    }
    #[doc = "Selects channel 3"]
    #[inline(always)]
    pub fn chan_3(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan3)
    }
    #[doc = "Selects channel 2"]
    #[inline(always)]
    pub fn chan_2(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan2)
    }
    #[doc = "Selects channel 1"]
    #[inline(always)]
    pub fn chan_1(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan1)
    }
    #[doc = "Selects channel 0"]
    #[inline(always)]
    pub fn chan_0(self) -> &'a mut crate::W<REG> {
        self.variant(Chansel::Chan0)
    }
}
#[doc = "Voltage reference selection. AREF- must be connected to on-board ground when external reference option is selected. Note: Writing value 0x3 defaults to INTREF.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Vrsel {
    #[doc = "2: Internal reference"]
    Intref = 2,
    #[doc = "1: External reference from AREF+/AREF- pins"]
    Extref = 1,
    #[doc = "0: VDDS reference"]
    Vdds = 0,
}
impl From<Vrsel> for u8 {
    #[inline(always)]
    fn from(variant: Vrsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Vrsel {
    type Ux = u8;
}
impl crate::IsEnum for Vrsel {}
#[doc = "Field `VRSEL` reader - Voltage reference selection. AREF- must be connected to on-board ground when external reference option is selected. Note: Writing value 0x3 defaults to INTREF."]
pub type VrselR = crate::FieldReader<Vrsel>;
impl VrselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Vrsel> {
        match self.bits {
            2 => Some(Vrsel::Intref),
            1 => Some(Vrsel::Extref),
            0 => Some(Vrsel::Vdds),
            _ => None,
        }
    }
    #[doc = "Internal reference"]
    #[inline(always)]
    pub fn is_intref(&self) -> bool {
        *self == Vrsel::Intref
    }
    #[doc = "External reference from AREF+/AREF- pins"]
    #[inline(always)]
    pub fn is_extref(&self) -> bool {
        *self == Vrsel::Extref
    }
    #[doc = "VDDS reference"]
    #[inline(always)]
    pub fn is_vdds(&self) -> bool {
        *self == Vrsel::Vdds
    }
}
#[doc = "Field `VRSEL` writer - Voltage reference selection. AREF- must be connected to on-board ground when external reference option is selected. Note: Writing value 0x3 defaults to INTREF."]
pub type VrselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Vrsel>;
impl<'a, REG> VrselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal reference"]
    #[inline(always)]
    pub fn intref(self) -> &'a mut crate::W<REG> {
        self.variant(Vrsel::Intref)
    }
    #[doc = "External reference from AREF+/AREF- pins"]
    #[inline(always)]
    pub fn extref(self) -> &'a mut crate::W<REG> {
        self.variant(Vrsel::Extref)
    }
    #[doc = "VDDS reference"]
    #[inline(always)]
    pub fn vdds(self) -> &'a mut crate::W<REG> {
        self.variant(Vrsel::Vdds)
    }
}
#[doc = "Selects the source of sample timer period between SCOMP0 and SCOMP1.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stime {
    #[doc = "1: Select SCOMP1"]
    SelScomp1 = 1,
    #[doc = "0: Select SCOMP0"]
    SelScomp0 = 0,
}
impl From<Stime> for bool {
    #[inline(always)]
    fn from(variant: Stime) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STIME` reader - Selects the source of sample timer period between SCOMP0 and SCOMP1."]
pub type StimeR = crate::BitReader<Stime>;
impl StimeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stime {
        match self.bits {
            true => Stime::SelScomp1,
            false => Stime::SelScomp0,
        }
    }
    #[doc = "Select SCOMP1"]
    #[inline(always)]
    pub fn is_sel_scomp1(&self) -> bool {
        *self == Stime::SelScomp1
    }
    #[doc = "Select SCOMP0"]
    #[inline(always)]
    pub fn is_sel_scomp0(&self) -> bool {
        *self == Stime::SelScomp0
    }
}
#[doc = "Field `STIME` writer - Selects the source of sample timer period between SCOMP0 and SCOMP1."]
pub type StimeW<'a, REG> = crate::BitWriter<'a, REG, Stime>;
impl<'a, REG> StimeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Select SCOMP1"]
    #[inline(always)]
    pub fn sel_scomp1(self) -> &'a mut crate::W<REG> {
        self.variant(Stime::SelScomp1)
    }
    #[doc = "Select SCOMP0"]
    #[inline(always)]
    pub fn sel_scomp0(self) -> &'a mut crate::W<REG> {
        self.variant(Stime::SelScomp0)
    }
}
#[doc = "Trigger policy. Indicates if a trigger will be needed to step to the next MEMCTL in the sequence or to perform next conversion in the case of repeat single channel conversions.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trg {
    #[doc = "1: Next conversion requires a trigger"]
    TriggerNext = 1,
    #[doc = "0: Next conversion is automatic"]
    AutoNext = 0,
}
impl From<Trg> for bool {
    #[inline(always)]
    fn from(variant: Trg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TRG` reader - Trigger policy. Indicates if a trigger will be needed to step to the next MEMCTL in the sequence or to perform next conversion in the case of repeat single channel conversions."]
pub type TrgR = crate::BitReader<Trg>;
impl TrgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Trg {
        match self.bits {
            true => Trg::TriggerNext,
            false => Trg::AutoNext,
        }
    }
    #[doc = "Next conversion requires a trigger"]
    #[inline(always)]
    pub fn is_trigger_next(&self) -> bool {
        *self == Trg::TriggerNext
    }
    #[doc = "Next conversion is automatic"]
    #[inline(always)]
    pub fn is_auto_next(&self) -> bool {
        *self == Trg::AutoNext
    }
}
#[doc = "Field `TRG` writer - Trigger policy. Indicates if a trigger will be needed to step to the next MEMCTL in the sequence or to perform next conversion in the case of repeat single channel conversions."]
pub type TrgW<'a, REG> = crate::BitWriter<'a, REG, Trg>;
impl<'a, REG> TrgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Next conversion requires a trigger"]
    #[inline(always)]
    pub fn trigger_next(self) -> &'a mut crate::W<REG> {
        self.variant(Trg::TriggerNext)
    }
    #[doc = "Next conversion is automatic"]
    #[inline(always)]
    pub fn auto_next(self) -> &'a mut crate::W<REG> {
        self.variant(Trg::AutoNext)
    }
}
#[doc = "Enable window comparator.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wincomp {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Wincomp> for bool {
    #[inline(always)]
    fn from(variant: Wincomp) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WINCOMP` reader - Enable window comparator."]
pub type WincompR = crate::BitReader<Wincomp>;
impl WincompR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wincomp {
        match self.bits {
            true => Wincomp::En,
            false => Wincomp::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Wincomp::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Wincomp::Dis
    }
}
#[doc = "Field `WINCOMP` writer - Enable window comparator."]
pub type WincompW<'a, REG> = crate::BitWriter<'a, REG, Wincomp>;
impl<'a, REG> WincompW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Wincomp::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Wincomp::Dis)
    }
}
impl R {
    #[doc = "Bits 0:4 - Input channel select."]
    #[inline(always)]
    pub fn chansel(&self) -> ChanselR {
        ChanselR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 8:9 - Voltage reference selection. AREF- must be connected to on-board ground when external reference option is selected. Note: Writing value 0x3 defaults to INTREF."]
    #[inline(always)]
    pub fn vrsel(&self) -> VrselR {
        VrselR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 12 - Selects the source of sample timer period between SCOMP0 and SCOMP1."]
    #[inline(always)]
    pub fn stime(&self) -> StimeR {
        StimeR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 24 - Trigger policy. Indicates if a trigger will be needed to step to the next MEMCTL in the sequence or to perform next conversion in the case of repeat single channel conversions."]
    #[inline(always)]
    pub fn trg(&self) -> TrgR {
        TrgR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 28 - Enable window comparator."]
    #[inline(always)]
    pub fn wincomp(&self) -> WincompR {
        WincompR::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - Input channel select."]
    #[inline(always)]
    #[must_use]
    pub fn chansel(&mut self) -> ChanselW<Memctl0Spec> {
        ChanselW::new(self, 0)
    }
    #[doc = "Bits 8:9 - Voltage reference selection. AREF- must be connected to on-board ground when external reference option is selected. Note: Writing value 0x3 defaults to INTREF."]
    #[inline(always)]
    #[must_use]
    pub fn vrsel(&mut self) -> VrselW<Memctl0Spec> {
        VrselW::new(self, 8)
    }
    #[doc = "Bit 12 - Selects the source of sample timer period between SCOMP0 and SCOMP1."]
    #[inline(always)]
    #[must_use]
    pub fn stime(&mut self) -> StimeW<Memctl0Spec> {
        StimeW::new(self, 12)
    }
    #[doc = "Bit 24 - Trigger policy. Indicates if a trigger will be needed to step to the next MEMCTL in the sequence or to perform next conversion in the case of repeat single channel conversions."]
    #[inline(always)]
    #[must_use]
    pub fn trg(&mut self) -> TrgW<Memctl0Spec> {
        TrgW::new(self, 24)
    }
    #[doc = "Bit 28 - Enable window comparator."]
    #[inline(always)]
    #[must_use]
    pub fn wincomp(&mut self) -> WincompW<Memctl0Spec> {
        WincompW::new(self, 28)
    }
}
#[doc = "Conversion Memory Control Register 0. CTL0.ENC must be set to 0 to write to this register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`memctl0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`memctl0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Memctl0Spec;
impl crate::RegisterSpec for Memctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`memctl0::R`](R) reader structure"]
impl crate::Readable for Memctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`memctl0::W`](W) writer structure"]
impl crate::Writable for Memctl0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MEMCTL0 to value 0"]
impl crate::Resettable for Memctl0Spec {
    const RESET_VALUE: u32 = 0;
}
