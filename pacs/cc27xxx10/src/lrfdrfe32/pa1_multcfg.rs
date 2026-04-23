#[doc = "Register `PA1_MULTCFG` reader"]
pub type R = crate::R<Pa1MultcfgSpec>;
#[doc = "Register `PA1_MULTCFG` writer"]
pub type W = crate::W<Pa1MultcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MultcfgMode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Signed = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Unsigned = 0,
}
impl From<MultcfgMode> for bool {
    #[inline(always)]
    fn from(variant: MultcfgMode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MULTCFG_MODE` reader - Internal. Only to be used through TI provided API."]
pub type MultcfgModeR = crate::BitReader<MultcfgMode>;
impl MultcfgModeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MultcfgMode {
        match self.bits {
            true => MultcfgMode::Signed,
            false => MultcfgMode::Unsigned,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_signed(&self) -> bool {
        *self == MultcfgMode::Signed
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_unsigned(&self) -> bool {
        *self == MultcfgMode::Unsigned
    }
}
#[doc = "Field `MULTCFG_MODE` writer - Internal. Only to be used through TI provided API."]
pub type MultcfgModeW<'a, REG> = crate::BitWriter<'a, REG, MultcfgMode>;
impl<'a, REG> MultcfgModeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn signed(self) -> &'a mut crate::W<REG> {
        self.variant(MultcfgMode::Signed)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn unsigned(self) -> &'a mut crate::W<REG> {
        self.variant(MultcfgMode::Unsigned)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pa1Ibboost {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Pa1Ibboost> for u8 {
    #[inline(always)]
    fn from(variant: Pa1Ibboost) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pa1Ibboost {
    type Ux = u8;
}
impl crate::IsEnum for Pa1Ibboost {}
#[doc = "Field `PA1_IBBOOST` reader - Internal. Only to be used through TI provided API."]
pub type Pa1IbboostR = crate::FieldReader<Pa1Ibboost>;
impl Pa1IbboostR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pa1Ibboost> {
        match self.bits {
            3 => Some(Pa1Ibboost::Max),
            0 => Some(Pa1Ibboost::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Pa1Ibboost::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Pa1Ibboost::Min
    }
}
#[doc = "Field `PA1_IBBOOST` writer - Internal. Only to be used through TI provided API."]
pub type Pa1IbboostW<'a, REG> = crate::FieldWriter<'a, REG, 2, Pa1Ibboost>;
impl<'a, REG> Pa1IbboostW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Ibboost::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Ibboost::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pa1Ib {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Max = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Pa1Ib> for u8 {
    #[inline(always)]
    fn from(variant: Pa1Ib) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pa1Ib {
    type Ux = u8;
}
impl crate::IsEnum for Pa1Ib {}
#[doc = "Field `PA1_IB` reader - Internal. Only to be used through TI provided API."]
pub type Pa1IbR = crate::FieldReader<Pa1Ib>;
impl Pa1IbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pa1Ib> {
        match self.bits {
            63 => Some(Pa1Ib::Max),
            0 => Some(Pa1Ib::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Pa1Ib::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Pa1Ib::Min
    }
}
#[doc = "Field `PA1_IB` writer - Internal. Only to be used through TI provided API."]
pub type Pa1IbW<'a, REG> = crate::FieldWriter<'a, REG, 6, Pa1Ib>;
impl<'a, REG> Pa1IbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Ib::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Ib::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pa1Gain {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Max = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Pa1Gain> for u8 {
    #[inline(always)]
    fn from(variant: Pa1Gain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pa1Gain {
    type Ux = u8;
}
impl crate::IsEnum for Pa1Gain {}
#[doc = "Field `PA1_GAIN` reader - Internal. Only to be used through TI provided API."]
pub type Pa1GainR = crate::FieldReader<Pa1Gain>;
impl Pa1GainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pa1Gain> {
        match self.bits {
            7 => Some(Pa1Gain::Max),
            0 => Some(Pa1Gain::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Pa1Gain::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Pa1Gain::Min
    }
}
#[doc = "Field `PA1_GAIN` writer - Internal. Only to be used through TI provided API."]
pub type Pa1GainW<'a, REG> = crate::FieldWriter<'a, REG, 3, Pa1Gain>;
impl<'a, REG> Pa1GainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Gain::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Gain::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pa1Mode {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Dbm20 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Dbm12 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Dbm5 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dbm0 = 0,
}
impl From<Pa1Mode> for u8 {
    #[inline(always)]
    fn from(variant: Pa1Mode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pa1Mode {
    type Ux = u8;
}
impl crate::IsEnum for Pa1Mode {}
#[doc = "Field `PA1_MODE` reader - Internal. Only to be used through TI provided API."]
pub type Pa1ModeR = crate::FieldReader<Pa1Mode>;
impl Pa1ModeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pa1Mode {
        match self.bits {
            3 => Pa1Mode::Dbm20,
            2 => Pa1Mode::Dbm12,
            1 => Pa1Mode::Dbm5,
            0 => Pa1Mode::Dbm0,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbm20(&self) -> bool {
        *self == Pa1Mode::Dbm20
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbm12(&self) -> bool {
        *self == Pa1Mode::Dbm12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbm5(&self) -> bool {
        *self == Pa1Mode::Dbm5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbm0(&self) -> bool {
        *self == Pa1Mode::Dbm0
    }
}
#[doc = "Field `PA1_MODE` writer - Internal. Only to be used through TI provided API."]
pub type Pa1ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2, Pa1Mode, crate::Safe>;
impl<'a, REG> Pa1ModeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbm20(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Mode::Dbm20)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbm12(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Mode::Dbm12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbm5(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Mode::Dbm5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbm0(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Mode::Dbm0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pa1Spare0 {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Max = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Pa1Spare0> for u8 {
    #[inline(always)]
    fn from(variant: Pa1Spare0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pa1Spare0 {
    type Ux = u8;
}
impl crate::IsEnum for Pa1Spare0 {}
#[doc = "Field `PA1_SPARE0` reader - Internal. Only to be used through TI provided API."]
pub type Pa1Spare0R = crate::FieldReader<Pa1Spare0>;
impl Pa1Spare0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pa1Spare0> {
        match self.bits {
            7 => Some(Pa1Spare0::Max),
            0 => Some(Pa1Spare0::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Pa1Spare0::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Pa1Spare0::Min
    }
}
#[doc = "Field `PA1_SPARE0` writer - Internal. Only to be used through TI provided API."]
pub type Pa1Spare0W<'a, REG> = crate::FieldWriter<'a, REG, 3, Pa1Spare0>;
impl<'a, REG> Pa1Spare0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Spare0::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Pa1Spare0::Min)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn multcfg_mode(&self) -> MultcfgModeR {
        MultcfgModeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa1_ibboost(&self) -> Pa1IbboostR {
        Pa1IbboostR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa1_ib(&self) -> Pa1IbR {
        Pa1IbR::new(((self.bits >> 18) & 0x3f) as u8)
    }
    #[doc = "Bits 24:26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa1_gain(&self) -> Pa1GainR {
        Pa1GainR::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 27:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa1_mode(&self) -> Pa1ModeR {
        Pa1ModeR::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 29:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa1_spare0(&self) -> Pa1Spare0R {
        Pa1Spare0R::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn multcfg_mode(&mut self) -> MultcfgModeW<Pa1MultcfgSpec> {
        MultcfgModeW::new(self, 0)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa1_ibboost(&mut self) -> Pa1IbboostW<Pa1MultcfgSpec> {
        Pa1IbboostW::new(self, 16)
    }
    #[doc = "Bits 18:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa1_ib(&mut self) -> Pa1IbW<Pa1MultcfgSpec> {
        Pa1IbW::new(self, 18)
    }
    #[doc = "Bits 24:26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa1_gain(&mut self) -> Pa1GainW<Pa1MultcfgSpec> {
        Pa1GainW::new(self, 24)
    }
    #[doc = "Bits 27:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa1_mode(&mut self) -> Pa1ModeW<Pa1MultcfgSpec> {
        Pa1ModeW::new(self, 27)
    }
    #[doc = "Bits 29:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa1_spare0(&mut self) -> Pa1Spare0W<Pa1MultcfgSpec> {
        Pa1Spare0W::new(self, 29)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa1_multcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa1_multcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pa1MultcfgSpec;
impl crate::RegisterSpec for Pa1MultcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pa1_multcfg::R`](R) reader structure"]
impl crate::Readable for Pa1MultcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`pa1_multcfg::W`](W) writer structure"]
impl crate::Writable for Pa1MultcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PA1_MULTCFG to value 0"]
impl crate::Resettable for Pa1MultcfgSpec {
    const RESET_VALUE: u32 = 0;
}
