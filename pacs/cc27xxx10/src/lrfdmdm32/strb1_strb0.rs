#[doc = "Register `STRB1_STRB0` writer"]
pub type W = crate::W<Strb1Strb0Spec>;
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
#[doc = "Field `COHRSINGLE` writer - Internal. Only to be used through TI provided API."]
pub type CohrsingleW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COHRFOFF` writer - Internal. Only to be used through TI provided API."]
pub type CohrfoffW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COHRIEEE` writer - Internal. Only to be used through TI provided API."]
pub type CohrieeeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becopy {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1becopy> for bool {
    #[inline(always)]
    fn from(variant: C1becopy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECOPY` writer - Internal. Only to be used through TI provided API."]
pub type C1becopyW<'a, REG> = crate::BitWriter<'a, REG, C1becopy>;
impl<'a, REG> C1becopyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1becopy::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1becopy::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum C1berot {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Rot16r = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Rot1l = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Rot1r = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Rot0 = 0,
}
impl From<C1berot> for u8 {
    #[inline(always)]
    fn from(variant: C1berot) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for C1berot {
    type Ux = u8;
}
impl crate::IsEnum for C1berot {}
#[doc = "Field `C1BEROT` writer - Internal. Only to be used through TI provided API."]
pub type C1berotW<'a, REG> = crate::FieldWriter<'a, REG, 2, C1berot, crate::Safe>;
impl<'a, REG> C1berotW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rot16r(self) -> &'a mut crate::W<REG> {
        self.variant(C1berot::Rot16r)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rot1l(self) -> &'a mut crate::W<REG> {
        self.variant(C1berot::Rot1l)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rot1r(self) -> &'a mut crate::W<REG> {
        self.variant(C1berot::Rot1r)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rot0(self) -> &'a mut crate::W<REG> {
        self.variant(C1berot::Rot0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bestall {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bestall> for bool {
    #[inline(always)]
    fn from(variant: C1bestall) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BESTALL` writer - Internal. Only to be used through TI provided API."]
pub type C1bestallW<'a, REG> = crate::BitWriter<'a, REG, C1bestall>;
impl<'a, REG> C1bestallW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bestall::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bestall::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1beadvance {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1beadvance> for bool {
    #[inline(always)]
    fn from(variant: C1beadvance) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEADVANCE` writer - Internal. Only to be used through TI provided API."]
pub type C1beadvanceW<'a, REG> = crate::BitWriter<'a, REG, C1beadvance>;
impl<'a, REG> C1beadvanceW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1beadvance::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1beadvance::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bepeaka {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bepeaka> for bool {
    #[inline(always)]
    fn from(variant: C1bepeaka) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEPEAKA` writer - Internal. Only to be used through TI provided API."]
pub type C1bepeakaW<'a, REG> = crate::BitWriter<'a, REG, C1bepeaka>;
impl<'a, REG> C1bepeakaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeaka::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeaka::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bepeakb {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bepeakb> for bool {
    #[inline(always)]
    fn from(variant: C1bepeakb) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEPEAKB` writer - Internal. Only to be used through TI provided API."]
pub type C1bepeakbW<'a, REG> = crate::BitWriter<'a, REG, C1bepeakb>;
impl<'a, REG> C1bepeakbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakb::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakb::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bepeakc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bepeakc> for bool {
    #[inline(always)]
    fn from(variant: C1bepeakc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEPEAKC` writer - Internal. Only to be used through TI provided API."]
pub type C1bepeakcW<'a, REG> = crate::BitWriter<'a, REG, C1bepeakc>;
impl<'a, REG> C1bepeakcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakc::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakc::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bepeakab {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bepeakab> for bool {
    #[inline(always)]
    fn from(variant: C1bepeakab) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEPEAKAB` writer - Internal. Only to be used through TI provided API."]
pub type C1bepeakabW<'a, REG> = crate::BitWriter<'a, REG, C1bepeakab>;
impl<'a, REG> C1bepeakabW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakab::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakab::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcapt0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcapt0> for bool {
    #[inline(always)]
    fn from(variant: Systcapt0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCAPT0` writer - Internal. Only to be used through TI provided API."]
pub type Systcapt0W<'a, REG> = crate::BitWriter<'a, REG, Systcapt0>;
impl<'a, REG> Systcapt0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcapt1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcapt1> for bool {
    #[inline(always)]
    fn from(variant: Systcapt1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCAPT1` writer - Internal. Only to be used through TI provided API."]
pub type Systcapt1W<'a, REG> = crate::BitWriter<'a, REG, Systcapt1>;
impl<'a, REG> Systcapt1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcapt2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcapt2> for bool {
    #[inline(always)]
    fn from(variant: Systcapt2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCAPT2` writer - Internal. Only to be used through TI provided API."]
pub type Systcapt2W<'a, REG> = crate::BitWriter<'a, REG, Systcapt2>;
impl<'a, REG> Systcapt2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt2::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt2::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmatrg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Dmatrg> for bool {
    #[inline(always)]
    fn from(variant: Dmatrg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMATRG` writer - Internal. Only to be used through TI provided API."]
pub type DmatrgW<'a, REG> = crate::BitWriter<'a, REG, Dmatrg>;
impl<'a, REG> DmatrgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dmatrg::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dmatrg::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rtrg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<S2rtrg> for bool {
    #[inline(always)]
    fn from(variant: S2rtrg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S2RTRG` writer - Internal. Only to be used through TI provided API."]
pub type S2rtrgW<'a, REG> = crate::BitWriter<'a, REG, S2rtrg>;
impl<'a, REG> S2rtrgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(S2rtrg::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(S2rtrg::Zero)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cmddone(&mut self) -> CmddoneW<Strb1Strb0Spec> {
        CmddoneW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsburst(&mut self) -> DsburstW<Strb1Strb0Spec> {
        DsburstW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timbalign(&mut self) -> TimbalignW<Strb1Strb0Spec> {
        TimbalignW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt0(&mut self) -> Evt0W<Strb1Strb0Spec> {
        Evt0W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt1(&mut self) -> Evt1W<Strb1Strb0Spec> {
        Evt1W::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt2(&mut self) -> Evt2W<Strb1Strb0Spec> {
        Evt2W::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt3(&mut self) -> Evt3W<Strb1Strb0Spec> {
        Evt3W::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mlseterm(&mut self) -> MlsetermW<Strb1Strb0Spec> {
        MlsetermW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt4(&mut self) -> Evt4W<Strb1Strb0Spec> {
        Evt4W::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt5(&mut self) -> Evt5W<Strb1Strb0Spec> {
        Evt5W::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timbstall(&mut self) -> TimbstallW<Strb1Strb0Spec> {
        TimbstallW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timbadvance(&mut self) -> TimbadvanceW<Strb1Strb0Spec> {
        TimbadvanceW::new(self, 11)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohrsingle(&mut self) -> CohrsingleW<Strb1Strb0Spec> {
        CohrsingleW::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohrfoff(&mut self) -> CohrfoffW<Strb1Strb0Spec> {
        CohrfoffW::new(self, 14)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohrieee(&mut self) -> CohrieeeW<Strb1Strb0Spec> {
        CohrieeeW::new(self, 15)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becopy(&mut self) -> C1becopyW<Strb1Strb0Spec> {
        C1becopyW::new(self, 16)
    }
    #[doc = "Bits 17:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1berot(&mut self) -> C1berotW<Strb1Strb0Spec> {
        C1berotW::new(self, 17)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bestall(&mut self) -> C1bestallW<Strb1Strb0Spec> {
        C1bestallW::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1beadvance(&mut self) -> C1beadvanceW<Strb1Strb0Spec> {
        C1beadvanceW::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bepeaka(&mut self) -> C1bepeakaW<Strb1Strb0Spec> {
        C1bepeakaW::new(self, 21)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bepeakb(&mut self) -> C1bepeakbW<Strb1Strb0Spec> {
        C1bepeakbW::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bepeakc(&mut self) -> C1bepeakcW<Strb1Strb0Spec> {
        C1bepeakcW::new(self, 23)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bepeakab(&mut self) -> C1bepeakabW<Strb1Strb0Spec> {
        C1bepeakabW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcapt0(&mut self) -> Systcapt0W<Strb1Strb0Spec> {
        Systcapt0W::new(self, 25)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcapt1(&mut self) -> Systcapt1W<Strb1Strb0Spec> {
        Systcapt1W::new(self, 26)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcapt2(&mut self) -> Systcapt2W<Strb1Strb0Spec> {
        Systcapt2W::new(self, 27)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dmatrg(&mut self) -> DmatrgW<Strb1Strb0Spec> {
        DmatrgW::new(self, 28)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s2rtrg(&mut self) -> S2rtrgW<Strb1Strb0Spec> {
        S2rtrgW::new(self, 29)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strb1_strb0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Strb1Strb0Spec;
impl crate::RegisterSpec for Strb1Strb0Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`strb1_strb0::W`](W) writer structure"]
impl crate::Writable for Strb1Strb0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets STRB1_STRB0 to value 0"]
impl crate::Resettable for Strb1Strb0Spec {
    const RESET_VALUE: u32 = 0;
}
