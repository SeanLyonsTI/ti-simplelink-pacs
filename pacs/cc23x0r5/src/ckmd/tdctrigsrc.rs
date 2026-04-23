#[doc = "Register `TDCTRIGSRC` reader"]
pub type R = crate::R<TdctrigsrcSpec>;
#[doc = "Register `TDCTRIGSRC` writer"]
pub type W = crate::W<TdctrigsrcSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum StartSrc {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    TdcPre = 31,
    #[doc = "20: Internal. Only to be used through TI provided API."]
    Dtb15 = 20,
    #[doc = "19: Internal. Only to be used through TI provided API."]
    Dtb14 = 19,
    #[doc = "18: Internal. Only to be used through TI provided API."]
    Dtb13 = 18,
    #[doc = "17: Internal. Only to be used through TI provided API."]
    Dtb12 = 17,
    #[doc = "16: Internal. Only to be used through TI provided API."]
    Dtb11 = 16,
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Dtb10 = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    Dtb9 = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    Dtb8 = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    Dtb7 = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    Dtb6 = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    Dtb5 = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    Dtb4 = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Dtb3 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Dtb2 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Dtb1 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Dtb0 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Gpi = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    LfclkDly = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Lfxt = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Lfosc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Lftick = 0,
}
impl From<StartSrc> for u8 {
    #[inline(always)]
    fn from(variant: StartSrc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for StartSrc {
    type Ux = u8;
}
impl crate::IsEnum for StartSrc {}
#[doc = "Field `START_SRC` reader - Internal. Only to be used through TI provided API."]
pub type StartSrcR = crate::FieldReader<StartSrc>;
impl StartSrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<StartSrc> {
        match self.bits {
            31 => Some(StartSrc::TdcPre),
            20 => Some(StartSrc::Dtb15),
            19 => Some(StartSrc::Dtb14),
            18 => Some(StartSrc::Dtb13),
            17 => Some(StartSrc::Dtb12),
            16 => Some(StartSrc::Dtb11),
            15 => Some(StartSrc::Dtb10),
            14 => Some(StartSrc::Dtb9),
            13 => Some(StartSrc::Dtb8),
            12 => Some(StartSrc::Dtb7),
            11 => Some(StartSrc::Dtb6),
            10 => Some(StartSrc::Dtb5),
            9 => Some(StartSrc::Dtb4),
            8 => Some(StartSrc::Dtb3),
            7 => Some(StartSrc::Dtb2),
            6 => Some(StartSrc::Dtb1),
            5 => Some(StartSrc::Dtb0),
            4 => Some(StartSrc::Gpi),
            3 => Some(StartSrc::LfclkDly),
            2 => Some(StartSrc::Lfxt),
            1 => Some(StartSrc::Lfosc),
            0 => Some(StartSrc::Lftick),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_tdc_pre(&self) -> bool {
        *self == StartSrc::TdcPre
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb15(&self) -> bool {
        *self == StartSrc::Dtb15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb14(&self) -> bool {
        *self == StartSrc::Dtb14
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb13(&self) -> bool {
        *self == StartSrc::Dtb13
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb12(&self) -> bool {
        *self == StartSrc::Dtb12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb11(&self) -> bool {
        *self == StartSrc::Dtb11
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb10(&self) -> bool {
        *self == StartSrc::Dtb10
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb9(&self) -> bool {
        *self == StartSrc::Dtb9
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb8(&self) -> bool {
        *self == StartSrc::Dtb8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb7(&self) -> bool {
        *self == StartSrc::Dtb7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb6(&self) -> bool {
        *self == StartSrc::Dtb6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb5(&self) -> bool {
        *self == StartSrc::Dtb5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb4(&self) -> bool {
        *self == StartSrc::Dtb4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb3(&self) -> bool {
        *self == StartSrc::Dtb3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb2(&self) -> bool {
        *self == StartSrc::Dtb2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb1(&self) -> bool {
        *self == StartSrc::Dtb1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb0(&self) -> bool {
        *self == StartSrc::Dtb0
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi(&self) -> bool {
        *self == StartSrc::Gpi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfclk_dly(&self) -> bool {
        *self == StartSrc::LfclkDly
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfxt(&self) -> bool {
        *self == StartSrc::Lfxt
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfosc(&self) -> bool {
        *self == StartSrc::Lfosc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lftick(&self) -> bool {
        *self == StartSrc::Lftick
    }
}
#[doc = "Field `START_SRC` writer - Internal. Only to be used through TI provided API."]
pub type StartSrcW<'a, REG> = crate::FieldWriter<'a, REG, 5, StartSrc>;
impl<'a, REG> StartSrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdc_pre(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::TdcPre)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb15(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb15)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb14(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb14)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb13(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb13)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb12(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb11(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb11)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb10(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb10)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb9(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb9)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb8(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb7(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb7)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb6(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb5(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb4(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb3(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb2(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb1(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb0(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Dtb0)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Gpi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfclk_dly(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::LfclkDly)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfxt(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Lfxt)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfosc(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Lfosc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lftick(self) -> &'a mut crate::W<REG> {
        self.variant(StartSrc::Lftick)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartPol {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Low = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    High = 0,
}
impl From<StartPol> for bool {
    #[inline(always)]
    fn from(variant: StartPol) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `START_POL` reader - Internal. Only to be used through TI provided API."]
pub type StartPolR = crate::BitReader<StartPol>;
impl StartPolR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> StartPol {
        match self.bits {
            true => StartPol::Low,
            false => StartPol::High,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == StartPol::Low
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == StartPol::High
    }
}
#[doc = "Field `START_POL` writer - Internal. Only to be used through TI provided API."]
pub type StartPolW<'a, REG> = crate::BitWriter<'a, REG, StartPol>;
impl<'a, REG> StartPolW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn low(self) -> &'a mut crate::W<REG> {
        self.variant(StartPol::Low)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn high(self) -> &'a mut crate::W<REG> {
        self.variant(StartPol::High)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum StopSrc {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    TdcPre = 31,
    #[doc = "20: Internal. Only to be used through TI provided API."]
    Dtb15 = 20,
    #[doc = "19: Internal. Only to be used through TI provided API."]
    Dtb14 = 19,
    #[doc = "18: Internal. Only to be used through TI provided API."]
    Dtb13 = 18,
    #[doc = "17: Internal. Only to be used through TI provided API."]
    Dtb12 = 17,
    #[doc = "16: Internal. Only to be used through TI provided API."]
    Dtb11 = 16,
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Dtb10 = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    Dtb9 = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    Dtb8 = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    Dtb7 = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    Dtb6 = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    Dtb5 = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    Dtb4 = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Dtb3 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Dtb2 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Dtb1 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Dtb0 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Gpi = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    LfclkDly = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Lfxt = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Lfosc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Lftick = 0,
}
impl From<StopSrc> for u8 {
    #[inline(always)]
    fn from(variant: StopSrc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for StopSrc {
    type Ux = u8;
}
impl crate::IsEnum for StopSrc {}
#[doc = "Field `STOP_SRC` reader - Internal. Only to be used through TI provided API."]
pub type StopSrcR = crate::FieldReader<StopSrc>;
impl StopSrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<StopSrc> {
        match self.bits {
            31 => Some(StopSrc::TdcPre),
            20 => Some(StopSrc::Dtb15),
            19 => Some(StopSrc::Dtb14),
            18 => Some(StopSrc::Dtb13),
            17 => Some(StopSrc::Dtb12),
            16 => Some(StopSrc::Dtb11),
            15 => Some(StopSrc::Dtb10),
            14 => Some(StopSrc::Dtb9),
            13 => Some(StopSrc::Dtb8),
            12 => Some(StopSrc::Dtb7),
            11 => Some(StopSrc::Dtb6),
            10 => Some(StopSrc::Dtb5),
            9 => Some(StopSrc::Dtb4),
            8 => Some(StopSrc::Dtb3),
            7 => Some(StopSrc::Dtb2),
            6 => Some(StopSrc::Dtb1),
            5 => Some(StopSrc::Dtb0),
            4 => Some(StopSrc::Gpi),
            3 => Some(StopSrc::LfclkDly),
            2 => Some(StopSrc::Lfxt),
            1 => Some(StopSrc::Lfosc),
            0 => Some(StopSrc::Lftick),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_tdc_pre(&self) -> bool {
        *self == StopSrc::TdcPre
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb15(&self) -> bool {
        *self == StopSrc::Dtb15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb14(&self) -> bool {
        *self == StopSrc::Dtb14
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb13(&self) -> bool {
        *self == StopSrc::Dtb13
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb12(&self) -> bool {
        *self == StopSrc::Dtb12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb11(&self) -> bool {
        *self == StopSrc::Dtb11
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb10(&self) -> bool {
        *self == StopSrc::Dtb10
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb9(&self) -> bool {
        *self == StopSrc::Dtb9
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb8(&self) -> bool {
        *self == StopSrc::Dtb8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb7(&self) -> bool {
        *self == StopSrc::Dtb7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb6(&self) -> bool {
        *self == StopSrc::Dtb6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb5(&self) -> bool {
        *self == StopSrc::Dtb5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb4(&self) -> bool {
        *self == StopSrc::Dtb4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb3(&self) -> bool {
        *self == StopSrc::Dtb3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb2(&self) -> bool {
        *self == StopSrc::Dtb2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb1(&self) -> bool {
        *self == StopSrc::Dtb1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb0(&self) -> bool {
        *self == StopSrc::Dtb0
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi(&self) -> bool {
        *self == StopSrc::Gpi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfclk_dly(&self) -> bool {
        *self == StopSrc::LfclkDly
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfxt(&self) -> bool {
        *self == StopSrc::Lfxt
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfosc(&self) -> bool {
        *self == StopSrc::Lfosc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lftick(&self) -> bool {
        *self == StopSrc::Lftick
    }
}
#[doc = "Field `STOP_SRC` writer - Internal. Only to be used through TI provided API."]
pub type StopSrcW<'a, REG> = crate::FieldWriter<'a, REG, 5, StopSrc>;
impl<'a, REG> StopSrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdc_pre(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::TdcPre)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb15(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb15)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb14(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb14)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb13(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb13)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb12(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb11(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb11)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb10(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb10)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb9(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb9)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb8(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb7(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb7)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb6(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb5(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb4(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb3(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb2(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb1(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb0(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Dtb0)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Gpi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfclk_dly(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::LfclkDly)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfxt(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Lfxt)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfosc(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Lfosc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lftick(self) -> &'a mut crate::W<REG> {
        self.variant(StopSrc::Lftick)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopPol {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Low = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    High = 0,
}
impl From<StopPol> for bool {
    #[inline(always)]
    fn from(variant: StopPol) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STOP_POL` reader - Internal. Only to be used through TI provided API."]
pub type StopPolR = crate::BitReader<StopPol>;
impl StopPolR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> StopPol {
        match self.bits {
            true => StopPol::Low,
            false => StopPol::High,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == StopPol::Low
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == StopPol::High
    }
}
#[doc = "Field `STOP_POL` writer - Internal. Only to be used through TI provided API."]
pub type StopPolW<'a, REG> = crate::BitWriter<'a, REG, StopPol>;
impl<'a, REG> StopPolW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn low(self) -> &'a mut crate::W<REG> {
        self.variant(StopPol::Low)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn high(self) -> &'a mut crate::W<REG> {
        self.variant(StopPol::High)
    }
}
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn start_src(&self) -> StartSrcR {
        StartSrcR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn start_pol(&self) -> StartPolR {
        StartPolR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stop_src(&self) -> StopSrcR {
        StopSrcR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stop_pol(&self) -> StopPolR {
        StopPolR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn start_src(&mut self) -> StartSrcW<TdctrigsrcSpec> {
        StartSrcW::new(self, 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn start_pol(&mut self) -> StartPolW<TdctrigsrcSpec> {
        StartPolW::new(self, 7)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stop_src(&mut self) -> StopSrcW<TdctrigsrcSpec> {
        StopSrcW::new(self, 8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stop_pol(&mut self) -> StopPolW<TdctrigsrcSpec> {
        StopPolW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdctrigsrc::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdctrigsrc::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdctrigsrcSpec;
impl crate::RegisterSpec for TdctrigsrcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdctrigsrc::R`](R) reader structure"]
impl crate::Readable for TdctrigsrcSpec {}
#[doc = "`write(|w| ..)` method takes [`tdctrigsrc::W`](W) writer structure"]
impl crate::Writable for TdctrigsrcSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TDCTRIGSRC to value 0"]
impl crate::Resettable for TdctrigsrcSpec {
    const RESET_VALUE: u32 = 0;
}
