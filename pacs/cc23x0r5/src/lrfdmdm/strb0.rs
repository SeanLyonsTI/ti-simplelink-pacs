#[doc = "Register `STRB0` reader"]
pub type R = crate::R<Strb0Spec>;
#[doc = "Register `STRB0` writer"]
pub type W = crate::W<Strb0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmddone {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Yes = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    No = 0,
}
impl From<Cmddone> for bool {
    #[inline(always)]
    fn from(variant: Cmddone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CMDDONE` writer - Internal. Only to be used through TI provided API."]
pub type CmddoneW<'a, REG> = crate::BitWriter<'a, REG, Cmddone>;
impl<'a, REG> CmddoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn yes(self) -> &'a mut crate::W<REG> {
        self.variant(Cmddone::Yes)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no(self) -> &'a mut crate::W<REG> {
        self.variant(Cmddone::No)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dsburst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Restart = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Dsburst> for bool {
    #[inline(always)]
    fn from(variant: Dsburst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DSBURST` writer - Internal. Only to be used through TI provided API."]
pub type DsburstW<'a, REG> = crate::BitWriter<'a, REG, Dsburst>;
impl<'a, REG> DsburstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn restart(self) -> &'a mut crate::W<REG> {
        self.variant(Dsburst::Restart)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Dsburst::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timbalign {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Timbalign> for bool {
    #[inline(always)]
    fn from(variant: Timbalign) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMBALIGN` reader - Internal. Only to be used through TI provided API."]
pub type TimbalignR = crate::BitReader<Timbalign>;
impl TimbalignR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timbalign {
        match self.bits {
            true => Timbalign::On,
            false => Timbalign::NoEffect,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Timbalign::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Timbalign::NoEffect
    }
}
#[doc = "Field `TIMBALIGN` writer - Internal. Only to be used through TI provided API."]
pub type TimbalignW<'a, REG> = crate::BitWriter<'a, REG, Timbalign>;
impl<'a, REG> TimbalignW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Timbalign::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Timbalign::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evt0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Evt0> for bool {
    #[inline(always)]
    fn from(variant: Evt0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVT0` reader - Internal. Only to be used through TI provided API."]
pub type Evt0R = crate::BitReader<Evt0>;
impl Evt0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Evt0 {
        match self.bits {
            true => Evt0::One,
            false => Evt0::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Evt0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Evt0::Zero
    }
}
#[doc = "Field `EVT0` writer - Internal. Only to be used through TI provided API."]
pub type Evt0W<'a, REG> = crate::BitWriter<'a, REG, Evt0>;
impl<'a, REG> Evt0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Evt0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Evt0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evt1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Evt1> for bool {
    #[inline(always)]
    fn from(variant: Evt1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVT1` reader - Internal. Only to be used through TI provided API."]
pub type Evt1R = crate::BitReader<Evt1>;
impl Evt1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Evt1 {
        match self.bits {
            true => Evt1::One,
            false => Evt1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Evt1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Evt1::Zero
    }
}
#[doc = "Field `EVT1` writer - Internal. Only to be used through TI provided API."]
pub type Evt1W<'a, REG> = crate::BitWriter<'a, REG, Evt1>;
impl<'a, REG> Evt1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Evt1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Evt1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evt2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Evt2> for bool {
    #[inline(always)]
    fn from(variant: Evt2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVT2` reader - Internal. Only to be used through TI provided API."]
pub type Evt2R = crate::BitReader<Evt2>;
impl Evt2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Evt2 {
        match self.bits {
            true => Evt2::One,
            false => Evt2::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Evt2::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Evt2::Zero
    }
}
#[doc = "Field `EVT2` writer - Internal. Only to be used through TI provided API."]
pub type Evt2W<'a, REG> = crate::BitWriter<'a, REG, Evt2>;
impl<'a, REG> Evt2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Evt2::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Evt2::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evt3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Evt3> for bool {
    #[inline(always)]
    fn from(variant: Evt3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVT3` writer - Internal. Only to be used through TI provided API."]
pub type Evt3W<'a, REG> = crate::BitWriter<'a, REG, Evt3>;
impl<'a, REG> Evt3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Evt3::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Evt3::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mlseterm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Mlseterm> for bool {
    #[inline(always)]
    fn from(variant: Mlseterm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MLSETERM` writer - Internal. Only to be used through TI provided API."]
pub type MlsetermW<'a, REG> = crate::BitWriter<'a, REG, Mlseterm>;
impl<'a, REG> MlsetermW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Mlseterm::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Mlseterm::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evt4 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Evt4> for bool {
    #[inline(always)]
    fn from(variant: Evt4) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVT4` writer - Internal. Only to be used through TI provided API."]
pub type Evt4W<'a, REG> = crate::BitWriter<'a, REG, Evt4>;
impl<'a, REG> Evt4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Evt4::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Evt4::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evt5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Evt5> for bool {
    #[inline(always)]
    fn from(variant: Evt5) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVT5` writer - Internal. Only to be used through TI provided API."]
pub type Evt5W<'a, REG> = crate::BitWriter<'a, REG, Evt5>;
impl<'a, REG> Evt5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Evt5::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Evt5::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timbstall {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Timbstall> for bool {
    #[inline(always)]
    fn from(variant: Timbstall) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMBSTALL` writer - Internal. Only to be used through TI provided API."]
pub type TimbstallW<'a, REG> = crate::BitWriter<'a, REG, Timbstall>;
impl<'a, REG> TimbstallW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Timbstall::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Timbstall::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timbadvance {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Timbadvance> for bool {
    #[inline(always)]
    fn from(variant: Timbadvance) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMBADVANCE` writer - Internal. Only to be used through TI provided API."]
pub type TimbadvanceW<'a, REG> = crate::BitWriter<'a, REG, Timbadvance>;
impl<'a, REG> TimbadvanceW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Timbadvance::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Timbadvance::NoEffect)
    }
}
impl R {
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timbalign(&self) -> TimbalignR {
        TimbalignR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt0(&self) -> Evt0R {
        Evt0R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt1(&self) -> Evt1R {
        Evt1R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn evt2(&self) -> Evt2R {
        Evt2R::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cmddone(&mut self) -> CmddoneW<Strb0Spec> {
        CmddoneW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsburst(&mut self) -> DsburstW<Strb0Spec> {
        DsburstW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timbalign(&mut self) -> TimbalignW<Strb0Spec> {
        TimbalignW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt0(&mut self) -> Evt0W<Strb0Spec> {
        Evt0W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt1(&mut self) -> Evt1W<Strb0Spec> {
        Evt1W::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt2(&mut self) -> Evt2W<Strb0Spec> {
        Evt2W::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt3(&mut self) -> Evt3W<Strb0Spec> {
        Evt3W::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mlseterm(&mut self) -> MlsetermW<Strb0Spec> {
        MlsetermW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt4(&mut self) -> Evt4W<Strb0Spec> {
        Evt4W::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt5(&mut self) -> Evt5W<Strb0Spec> {
        Evt5W::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timbstall(&mut self) -> TimbstallW<Strb0Spec> {
        TimbstallW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timbadvance(&mut self) -> TimbadvanceW<Strb0Spec> {
        TimbadvanceW::new(self, 11)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`strb0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strb0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Strb0Spec;
impl crate::RegisterSpec for Strb0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`strb0::R`](R) reader structure"]
impl crate::Readable for Strb0Spec {}
#[doc = "`write(|w| ..)` method takes [`strb0::W`](W) writer structure"]
impl crate::Writable for Strb0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets STRB0 to value 0"]
impl crate::Resettable for Strb0Spec {
    const RESET_VALUE: u32 = 0;
}
