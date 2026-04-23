#[doc = "Register `PA1` reader"]
pub type R = crate::R<Pa1Spec>;
#[doc = "Register `PA1` writer"]
pub type W = crate::W<Pa1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ibboost {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Ibboost> for u8 {
    #[inline(always)]
    fn from(variant: Ibboost) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ibboost {
    type Ux = u8;
}
impl crate::IsEnum for Ibboost {}
#[doc = "Field `IBBOOST` reader - Internal. Only to be used through TI provided API."]
pub type IbboostR = crate::FieldReader<Ibboost>;
impl IbboostR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ibboost> {
        match self.bits {
            3 => Some(Ibboost::Max),
            0 => Some(Ibboost::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Ibboost::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Ibboost::Min
    }
}
#[doc = "Field `IBBOOST` writer - Internal. Only to be used through TI provided API."]
pub type IbboostW<'a, REG> = crate::FieldWriter<'a, REG, 2, Ibboost>;
impl<'a, REG> IbboostW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Ibboost::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Ibboost::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ib {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Max = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Ib> for u8 {
    #[inline(always)]
    fn from(variant: Ib) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ib {
    type Ux = u8;
}
impl crate::IsEnum for Ib {}
#[doc = "Field `IB` reader - Internal. Only to be used through TI provided API."]
pub type IbR = crate::FieldReader<Ib>;
impl IbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ib> {
        match self.bits {
            63 => Some(Ib::Max),
            0 => Some(Ib::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Ib::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Ib::Min
    }
}
#[doc = "Field `IB` writer - Internal. Only to be used through TI provided API."]
pub type IbW<'a, REG> = crate::FieldWriter<'a, REG, 6, Ib>;
impl<'a, REG> IbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Ib::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Ib::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gain {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Max = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Gain> for u8 {
    #[inline(always)]
    fn from(variant: Gain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Gain {
    type Ux = u8;
}
impl crate::IsEnum for Gain {}
#[doc = "Field `GAIN` reader - Internal. Only to be used through TI provided API."]
pub type GainR = crate::FieldReader<Gain>;
impl GainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Gain> {
        match self.bits {
            7 => Some(Gain::Max),
            0 => Some(Gain::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Gain::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Gain::Min
    }
}
#[doc = "Field `GAIN` writer - Internal. Only to be used through TI provided API."]
pub type GainW<'a, REG> = crate::FieldWriter<'a, REG, 3, Gain>;
impl<'a, REG> GainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Gain::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Gain::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Dbm20 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Dbm12 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Dbm5 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dbm0 = 0,
}
impl From<Mode> for u8 {
    #[inline(always)]
    fn from(variant: Mode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mode {
    type Ux = u8;
}
impl crate::IsEnum for Mode {}
#[doc = "Field `MODE` reader - Internal. Only to be used through TI provided API."]
pub type ModeR = crate::FieldReader<Mode>;
impl ModeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mode {
        match self.bits {
            3 => Mode::Dbm20,
            2 => Mode::Dbm12,
            1 => Mode::Dbm5,
            0 => Mode::Dbm0,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbm20(&self) -> bool {
        *self == Mode::Dbm20
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbm12(&self) -> bool {
        *self == Mode::Dbm12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbm5(&self) -> bool {
        *self == Mode::Dbm5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dbm0(&self) -> bool {
        *self == Mode::Dbm0
    }
}
#[doc = "Field `MODE` writer - Internal. Only to be used through TI provided API."]
pub type ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2, Mode, crate::Safe>;
impl<'a, REG> ModeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbm20(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::Dbm20)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbm12(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::Dbm12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbm5(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::Dbm5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbm0(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::Dbm0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare0 {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Max = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Spare0> for u8 {
    #[inline(always)]
    fn from(variant: Spare0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare0 {
    type Ux = u8;
}
impl crate::IsEnum for Spare0 {}
#[doc = "Field `SPARE0` reader - Internal. Only to be used through TI provided API."]
pub type Spare0R = crate::FieldReader<Spare0>;
impl Spare0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare0> {
        match self.bits {
            7 => Some(Spare0::Max),
            0 => Some(Spare0::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Spare0::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Spare0::Min
    }
}
#[doc = "Field `SPARE0` writer - Internal. Only to be used through TI provided API."]
pub type Spare0W<'a, REG> = crate::FieldWriter<'a, REG, 3, Spare0>;
impl<'a, REG> Spare0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Spare0::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Spare0::Min)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ibboost(&self) -> IbboostR {
        IbboostR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ib(&self) -> IbR {
        IbR::new(((self.bits >> 2) & 0x3f) as u8)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain(&self) -> GainR {
        GainR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mode(&self) -> ModeR {
        ModeR::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare0(&self) -> Spare0R {
        Spare0R::new(((self.bits >> 13) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ibboost(&mut self) -> IbboostW<Pa1Spec> {
        IbboostW::new(self, 0)
    }
    #[doc = "Bits 2:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ib(&mut self) -> IbW<Pa1Spec> {
        IbW::new(self, 2)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gain(&mut self) -> GainW<Pa1Spec> {
        GainW::new(self, 8)
    }
    #[doc = "Bits 11:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mode(&mut self) -> ModeW<Pa1Spec> {
        ModeW::new(self, 11)
    }
    #[doc = "Bits 13:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare0(&mut self) -> Spare0W<Pa1Spec> {
        Spare0W::new(self, 13)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pa1Spec;
impl crate::RegisterSpec for Pa1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pa1::R`](R) reader structure"]
impl crate::Readable for Pa1Spec {}
#[doc = "`write(|w| ..)` method takes [`pa1::W`](W) writer structure"]
impl crate::Writable for Pa1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PA1 to value 0"]
impl crate::Resettable for Pa1Spec {
    const RESET_VALUE: u32 = 0;
}
