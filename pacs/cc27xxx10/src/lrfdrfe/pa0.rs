#[doc = "Register `PA0` reader"]
pub type R = crate::R<Pa0Spec>;
#[doc = "Register `PA0` writer"]
pub type W = crate::W<Pa0Spec>;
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
pub enum Spare2 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Spare2> for u8 {
    #[inline(always)]
    fn from(variant: Spare2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare2 {
    type Ux = u8;
}
impl crate::IsEnum for Spare2 {}
#[doc = "Field `SPARE2` reader - Internal. Only to be used through TI provided API."]
pub type Spare2R = crate::FieldReader<Spare2>;
impl Spare2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare2> {
        match self.bits {
            3 => Some(Spare2::Max),
            0 => Some(Spare2::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Spare2::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Spare2::Min
    }
}
#[doc = "Field `SPARE2` writer - Internal. Only to be used through TI provided API."]
pub type Spare2W<'a, REG> = crate::FieldWriter<'a, REG, 2, Spare2>;
impl<'a, REG> Spare2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Spare2::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Spare2::Min)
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
#[repr(u8)]
pub enum Vcadjfrst {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Max = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Vcadjfrst> for u8 {
    #[inline(always)]
    fn from(variant: Vcadjfrst) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Vcadjfrst {
    type Ux = u8;
}
impl crate::IsEnum for Vcadjfrst {}
#[doc = "Field `VCADJFRST` reader - Internal. Only to be used through TI provided API."]
pub type VcadjfrstR = crate::FieldReader<Vcadjfrst>;
impl VcadjfrstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Vcadjfrst> {
        match self.bits {
            7 => Some(Vcadjfrst::Max),
            0 => Some(Vcadjfrst::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Vcadjfrst::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Vcadjfrst::Min
    }
}
#[doc = "Field `VCADJFRST` writer - Internal. Only to be used through TI provided API."]
pub type VcadjfrstW<'a, REG> = crate::FieldWriter<'a, REG, 3, Vcadjfrst>;
impl<'a, REG> VcadjfrstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Vcadjfrst::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Vcadjfrst::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Vcadjscnd {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Max = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Vcadjscnd> for u8 {
    #[inline(always)]
    fn from(variant: Vcadjscnd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Vcadjscnd {
    type Ux = u8;
}
impl crate::IsEnum for Vcadjscnd {}
#[doc = "Field `VCADJSCND` reader - Internal. Only to be used through TI provided API."]
pub type VcadjscndR = crate::FieldReader<Vcadjscnd>;
impl VcadjscndR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Vcadjscnd> {
        match self.bits {
            7 => Some(Vcadjscnd::Max),
            0 => Some(Vcadjscnd::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Vcadjscnd::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Vcadjscnd::Min
    }
}
#[doc = "Field `VCADJSCND` writer - Internal. Only to be used through TI provided API."]
pub type VcadjscndW<'a, REG> = crate::FieldWriter<'a, REG, 3, Vcadjscnd>;
impl<'a, REG> VcadjscndW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Vcadjscnd::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Vcadjscnd::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pa20dbmesdctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pa20dbmesdctl> for bool {
    #[inline(always)]
    fn from(variant: Pa20dbmesdctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PA20DBMESDCTL` reader - Internal. Only to be used through TI provided API."]
pub type Pa20dbmesdctlR = crate::BitReader<Pa20dbmesdctl>;
impl Pa20dbmesdctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pa20dbmesdctl {
        match self.bits {
            true => Pa20dbmesdctl::One,
            false => Pa20dbmesdctl::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pa20dbmesdctl::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pa20dbmesdctl::Zero
    }
}
#[doc = "Field `PA20DBMESDCTL` writer - Internal. Only to be used through TI provided API."]
pub type Pa20dbmesdctlW<'a, REG> = crate::BitWriter<'a, REG, Pa20dbmesdctl>;
impl<'a, REG> Pa20dbmesdctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Pa20dbmesdctl::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Pa20dbmesdctl::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Biassel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Biassel> for bool {
    #[inline(always)]
    fn from(variant: Biassel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BIASSEL` reader - Internal. Only to be used through TI provided API."]
pub type BiasselR = crate::BitReader<Biassel>;
impl BiasselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Biassel {
        match self.bits {
            true => Biassel::One,
            false => Biassel::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Biassel::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Biassel::Zero
    }
}
#[doc = "Field `BIASSEL` writer - Internal. Only to be used through TI provided API."]
pub type BiasselW<'a, REG> = crate::BitWriter<'a, REG, Biassel>;
impl<'a, REG> BiasselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Biassel::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Biassel::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare14 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Spare14> for u8 {
    #[inline(always)]
    fn from(variant: Spare14) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare14 {
    type Ux = u8;
}
impl crate::IsEnum for Spare14 {}
#[doc = "Field `SPARE14` reader - Internal. Only to be used through TI provided API."]
pub type Spare14R = crate::FieldReader<Spare14>;
impl Spare14R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare14> {
        match self.bits {
            3 => Some(Spare14::Max),
            0 => Some(Spare14::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Spare14::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Spare14::Min
    }
}
#[doc = "Field `SPARE14` writer - Internal. Only to be used through TI provided API."]
pub type Spare14W<'a, REG> = crate::FieldWriter<'a, REG, 2, Spare14>;
impl<'a, REG> Spare14W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Spare14::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Spare14::Min)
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
    pub fn spare2(&self) -> Spare2R {
        Spare2R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rc(&self) -> RcR {
        RcR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vcadjfrst(&self) -> VcadjfrstR {
        VcadjfrstR::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vcadjscnd(&self) -> VcadjscndR {
        VcadjscndR::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa20dbmesdctl(&self) -> Pa20dbmesdctlR {
        Pa20dbmesdctlR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn biassel(&self) -> BiasselR {
        BiasselR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare14(&self) -> Spare14R {
        Spare14R::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<Pa0Spec> {
        EnW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ramp(&mut self) -> RampW<Pa0Spec> {
        RampW::new(self, 1)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare2(&mut self) -> Spare2W<Pa0Spec> {
        Spare2W::new(self, 2)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rc(&mut self) -> RcW<Pa0Spec> {
        RcW::new(self, 4)
    }
    #[doc = "Bits 6:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vcadjfrst(&mut self) -> VcadjfrstW<Pa0Spec> {
        VcadjfrstW::new(self, 6)
    }
    #[doc = "Bits 9:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vcadjscnd(&mut self) -> VcadjscndW<Pa0Spec> {
        VcadjscndW::new(self, 9)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa20dbmesdctl(&mut self) -> Pa20dbmesdctlW<Pa0Spec> {
        Pa20dbmesdctlW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn biassel(&mut self) -> BiasselW<Pa0Spec> {
        BiasselW::new(self, 13)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare14(&mut self) -> Spare14W<Pa0Spec> {
        Spare14W::new(self, 14)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pa0Spec;
impl crate::RegisterSpec for Pa0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pa0::R`](R) reader structure"]
impl crate::Readable for Pa0Spec {}
#[doc = "`write(|w| ..)` method takes [`pa0::W`](W) writer structure"]
impl crate::Writable for Pa0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PA0 to value 0"]
impl crate::Resettable for Pa0Spec {
    const RESET_VALUE: u32 = 0;
}
