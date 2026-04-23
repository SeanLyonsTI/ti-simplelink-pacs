#[doc = "Register `PA1` reader"]
pub type R = crate::R<Pa1Spec>;
#[doc = "Register `PA1` writer"]
pub type W = crate::W<Pa1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum En {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<En> for bool {
    #[inline(always)]
    fn from(variant: En) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EN` reader - Internal. Only to be used through TI provided API."]
pub type EnR = crate::BitReader<En>;
impl EnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> En {
        match self.bits {
            true => En::En,
            false => En::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == En::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == En::Dis
    }
}
#[doc = "Field `EN` writer - Internal. Only to be used through TI provided API."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG, En>;
impl<'a, REG> EnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(En::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(En::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ramp {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Up = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Down = 0,
}
impl From<Ramp> for bool {
    #[inline(always)]
    fn from(variant: Ramp) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RAMP` reader - Internal. Only to be used through TI provided API."]
pub type RampR = crate::BitReader<Ramp>;
impl RampR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ramp {
        match self.bits {
            true => Ramp::Up,
            false => Ramp::Down,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_up(&self) -> bool {
        *self == Ramp::Up
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_down(&self) -> bool {
        *self == Ramp::Down
    }
}
#[doc = "Field `RAMP` writer - Internal. Only to be used through TI provided API."]
pub type RampW<'a, REG> = crate::BitWriter<'a, REG, Ramp>;
impl<'a, REG> RampW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn up(self) -> &'a mut crate::W<REG> {
        self.variant(Ramp::Up)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn down(self) -> &'a mut crate::W<REG> {
        self.variant(Ramp::Down)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Rc {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Rc> for u8 {
    #[inline(always)]
    fn from(variant: Rc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rc {
    type Ux = u8;
}
impl crate::IsEnum for Rc {}
#[doc = "Field `RC` reader - Internal. Only to be used through TI provided API."]
pub type RcR = crate::FieldReader<Rc>;
impl RcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rc> {
        match self.bits {
            3 => Some(Rc::Max),
            0 => Some(Rc::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Rc::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Rc::Min
    }
}
#[doc = "Field `RC` writer - Internal. Only to be used through TI provided API."]
pub type RcW<'a, REG> = crate::FieldWriter<'a, REG, 2, Rc>;
impl<'a, REG> RcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Rc::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Rc::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ldoatst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ldoatst> for bool {
    #[inline(always)]
    fn from(variant: Ldoatst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LDOATST` reader - Internal. Only to be used through TI provided API."]
pub type LdoatstR = crate::BitReader<Ldoatst>;
impl LdoatstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ldoatst {
        match self.bits {
            true => Ldoatst::En,
            false => Ldoatst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ldoatst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ldoatst::Dis
    }
}
#[doc = "Field `LDOATST` writer - Internal. Only to be used through TI provided API."]
pub type LdoatstW<'a, REG> = crate::BitWriter<'a, REG, Ldoatst>;
impl<'a, REG> LdoatstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ldoatst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ldoatst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ldoitst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ldoitst> for bool {
    #[inline(always)]
    fn from(variant: Ldoitst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LDOITST` reader - Internal. Only to be used through TI provided API."]
pub type LdoitstR = crate::BitReader<Ldoitst>;
impl LdoitstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ldoitst {
        match self.bits {
            true => Ldoitst::En,
            false => Ldoitst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ldoitst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ldoitst::Dis
    }
}
#[doc = "Field `LDOITST` writer - Internal. Only to be used through TI provided API."]
pub type LdoitstW<'a, REG> = crate::BitWriter<'a, REG, Ldoitst>;
impl<'a, REG> LdoitstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ldoitst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ldoitst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mixatst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mixatst> for bool {
    #[inline(always)]
    fn from(variant: Mixatst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MIXATST` reader - Internal. Only to be used through TI provided API."]
pub type MixatstR = crate::BitReader<Mixatst>;
impl MixatstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mixatst {
        match self.bits {
            true => Mixatst::En,
            false => Mixatst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mixatst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mixatst::Dis
    }
}
#[doc = "Field `MIXATST` writer - Internal. Only to be used through TI provided API."]
pub type MixatstW<'a, REG> = crate::BitWriter<'a, REG, Mixatst>;
impl<'a, REG> MixatstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mixatst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mixatst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Spare {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Spare> for u16 {
    #[inline(always)]
    fn from(variant: Spare) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare {
    type Ux = u16;
}
impl crate::IsEnum for Spare {}
#[doc = "Field `SPARE` reader - Internal. Only to be used through TI provided API."]
pub type SpareR = crate::FieldReader<Spare>;
impl SpareR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare> {
        match self.bits {
            3 => Some(Spare::Max),
            0 => Some(Spare::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Spare::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Spare::Min
    }
}
#[doc = "Field `SPARE` writer - Internal. Only to be used through TI provided API."]
pub type SpareW<'a, REG> = crate::FieldWriter<'a, REG, 9, Spare>;
impl<'a, REG> SpareW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Spare::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Spare::Min)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ramp(&self) -> RampR {
        RampR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rc(&self) -> RcR {
        RcR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldoatst(&self) -> LdoatstR {
        LdoatstR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldoitst(&self) -> LdoitstR {
        LdoitstR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mixatst(&self) -> MixatstR {
        MixatstR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare(&self) -> SpareR {
        SpareR::new(((self.bits >> 7) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<Pa1Spec> {
        EnW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ramp(&mut self) -> RampW<Pa1Spec> {
        RampW::new(self, 1)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rc(&mut self) -> RcW<Pa1Spec> {
        RcW::new(self, 2)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ldoatst(&mut self) -> LdoatstW<Pa1Spec> {
        LdoatstW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ldoitst(&mut self) -> LdoitstW<Pa1Spec> {
        LdoitstW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mixatst(&mut self) -> MixatstW<Pa1Spec> {
        MixatstW::new(self, 6)
    }
    #[doc = "Bits 7:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare(&mut self) -> SpareW<Pa1Spec> {
        SpareW::new(self, 7)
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
