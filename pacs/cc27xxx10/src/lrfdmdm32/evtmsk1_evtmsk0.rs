#[doc = "Register `EVTMSK1_EVTMSK0` reader"]
pub type R = crate::R<Evtmsk1Evtmsk0Spec>;
#[doc = "Register `EVTMSK1_EVTMSK0` writer"]
pub type W = crate::W<Evtmsk1Evtmsk0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmapi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mdmapi> for bool {
    #[inline(always)]
    fn from(variant: Mdmapi) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMAPI` reader - Internal. Only to be used through TI provided API."]
pub type MdmapiR = crate::BitReader<Mdmapi>;
impl MdmapiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmapi {
        match self.bits {
            true => Mdmapi::En,
            false => Mdmapi::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mdmapi::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mdmapi::Dis
    }
}
#[doc = "Field `MDMAPI` writer - Internal. Only to be used through TI provided API."]
pub type MdmapiW<'a, REG> = crate::BitWriter<'a, REG, Mdmapi>;
impl<'a, REG> MdmapiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmapi::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmapi::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Timer> for bool {
    #[inline(always)]
    fn from(variant: Timer) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMER` reader - Internal. Only to be used through TI provided API."]
pub type TimerR = crate::BitReader<Timer>;
impl TimerR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timer {
        match self.bits {
            true => Timer::En,
            false => Timer::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Timer::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Timer::Dis
    }
}
#[doc = "Field `TIMER` writer - Internal. Only to be used through TI provided API."]
pub type TimerW<'a, REG> = crate::BitWriter<'a, REG, Timer>;
impl<'a, REG> TimerW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Timer::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Timer::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clken4baud {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Clken4baud> for bool {
    #[inline(always)]
    fn from(variant: Clken4baud) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLKEN4BAUD` reader - Internal. Only to be used through TI provided API."]
pub type Clken4baudR = crate::BitReader<Clken4baud>;
impl Clken4baudR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clken4baud {
        match self.bits {
            true => Clken4baud::En,
            false => Clken4baud::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Clken4baud::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Clken4baud::Dis
    }
}
#[doc = "Field `CLKEN4BAUD` writer - Internal. Only to be used through TI provided API."]
pub type Clken4baudW<'a, REG> = crate::BitWriter<'a, REG, Clken4baud>;
impl<'a, REG> Clken4baudW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Clken4baud::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Clken4baud::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifounfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fifounfl> for bool {
    #[inline(always)]
    fn from(variant: Fifounfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFOUNFL` reader - Internal. Only to be used through TI provided API."]
pub type FifounflR = crate::BitReader<Fifounfl>;
impl FifounflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fifounfl {
        match self.bits {
            true => Fifounfl::En,
            false => Fifounfl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fifounfl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fifounfl::Dis
    }
}
#[doc = "Field `FIFOUNFL` writer - Internal. Only to be used through TI provided API."]
pub type FifounflW<'a, REG> = crate::BitWriter<'a, REG, Fifounfl>;
impl<'a, REG> FifounflW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fifounfl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fifounfl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifoovfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fifoovfl> for bool {
    #[inline(always)]
    fn from(variant: Fifoovfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFOOVFL` reader - Internal. Only to be used through TI provided API."]
pub type FifoovflR = crate::BitReader<Fifoovfl>;
impl FifoovflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fifoovfl {
        match self.bits {
            true => Fifoovfl::En,
            false => Fifoovfl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fifoovfl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fifoovfl::Dis
    }
}
#[doc = "Field `FIFOOVFL` writer - Internal. Only to be used through TI provided API."]
pub type FifoovflW<'a, REG> = crate::BitWriter<'a, REG, Fifoovfl>;
impl<'a, REG> FifoovflW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fifoovfl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fifoovfl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfecmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rfecmd> for bool {
    #[inline(always)]
    fn from(variant: Rfecmd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFECMD` reader - Internal. Only to be used through TI provided API."]
pub type RfecmdR = crate::BitReader<Rfecmd>;
impl RfecmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rfecmd {
        match self.bits {
            true => Rfecmd::En,
            false => Rfecmd::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rfecmd::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rfecmd::Dis
    }
}
#[doc = "Field `RFECMD` writer - Internal. Only to be used through TI provided API."]
pub type RfecmdW<'a, REG> = crate::BitWriter<'a, REG, Rfecmd>;
impl<'a, REG> RfecmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmd::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmd::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counter {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Counter> for bool {
    #[inline(always)]
    fn from(variant: Counter) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `COUNTER` reader - Internal. Only to be used through TI provided API."]
pub type CounterR = crate::BitReader<Counter>;
impl CounterR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Counter {
        match self.bits {
            true => Counter::En,
            false => Counter::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Counter::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Counter::Dis
    }
}
#[doc = "Field `COUNTER` writer - Internal. Only to be used through TI provided API."]
pub type CounterW<'a, REG> = crate::BitWriter<'a, REG, Counter>;
impl<'a, REG> CounterW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Counter::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Counter::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifowr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fifowr> for bool {
    #[inline(always)]
    fn from(variant: Fifowr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFOWR` reader - Internal. Only to be used through TI provided API."]
pub type FifowrR = crate::BitReader<Fifowr>;
impl FifowrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fifowr {
        match self.bits {
            true => Fifowr::En,
            false => Fifowr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fifowr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fifowr::Dis
    }
}
#[doc = "Field `FIFOWR` writer - Internal. Only to be used through TI provided API."]
pub type FifowrW<'a, REG> = crate::BitWriter<'a, REG, Fifowr>;
impl<'a, REG> FifowrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowr::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systimevt0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Systimevt0> for bool {
    #[inline(always)]
    fn from(variant: Systimevt0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTIMEVT0` reader - Internal. Only to be used through TI provided API."]
pub type Systimevt0R = crate::BitReader<Systimevt0>;
impl Systimevt0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systimevt0 {
        match self.bits {
            true => Systimevt0::En,
            false => Systimevt0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Systimevt0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Systimevt0::Dis
    }
}
#[doc = "Field `SYSTIMEVT0` writer - Internal. Only to be used through TI provided API."]
pub type Systimevt0W<'a, REG> = crate::BitWriter<'a, REG, Systimevt0>;
impl<'a, REG> Systimevt0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt0::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt0::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systimevt1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Systimevt1> for bool {
    #[inline(always)]
    fn from(variant: Systimevt1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTIMEVT1` reader - Internal. Only to be used through TI provided API."]
pub type Systimevt1R = crate::BitReader<Systimevt1>;
impl Systimevt1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systimevt1 {
        match self.bits {
            true => Systimevt1::En,
            false => Systimevt1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Systimevt1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Systimevt1::Dis
    }
}
#[doc = "Field `SYSTIMEVT1` writer - Internal. Only to be used through TI provided API."]
pub type Systimevt1W<'a, REG> = crate::BitWriter<'a, REG, Systimevt1>;
impl<'a, REG> Systimevt1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt1::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt1::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systimevt2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Systimevt2> for bool {
    #[inline(always)]
    fn from(variant: Systimevt2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTIMEVT2` reader - Internal. Only to be used through TI provided API."]
pub type Systimevt2R = crate::BitReader<Systimevt2>;
impl Systimevt2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systimevt2 {
        match self.bits {
            true => Systimevt2::En,
            false => Systimevt2::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Systimevt2::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Systimevt2::Dis
    }
}
#[doc = "Field `SYSTIMEVT2` writer - Internal. Only to be used through TI provided API."]
pub type Systimevt2W<'a, REG> = crate::BitWriter<'a, REG, Systimevt2>;
impl<'a, REG> Systimevt2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt2::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt2::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frac {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Frac> for bool {
    #[inline(always)]
    fn from(variant: Frac) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FRAC` reader - Internal. Only to be used through TI provided API."]
pub type FracR = crate::BitReader<Frac>;
impl FracR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Frac {
        match self.bits {
            true => Frac::En,
            false => Frac::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Frac::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Frac::Dis
    }
}
#[doc = "Field `FRAC` writer - Internal. Only to be used through TI provided API."]
pub type FracW<'a, REG> = crate::BitWriter<'a, REG, Frac>;
impl<'a, REG> FracW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Frac::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Frac::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bdec {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bdec> for bool {
    #[inline(always)]
    fn from(variant: Bdec) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BDEC` reader - Internal. Only to be used through TI provided API."]
pub type BdecR = crate::BitReader<Bdec>;
impl BdecR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bdec {
        match self.bits {
            true => Bdec::En,
            false => Bdec::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bdec::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bdec::Dis
    }
}
#[doc = "Field `BDEC` writer - Internal. Only to be used through TI provided API."]
pub type BdecW<'a, REG> = crate::BitWriter<'a, REG, Bdec>;
impl<'a, REG> BdecW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bdec::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bdec::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rfedat> for bool {
    #[inline(always)]
    fn from(variant: Rfedat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFEDAT` reader - Internal. Only to be used through TI provided API."]
pub type RfedatR = crate::BitReader<Rfedat>;
impl RfedatR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rfedat {
        match self.bits {
            true => Rfedat::En,
            false => Rfedat::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rfedat::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rfedat::Dis
    }
}
#[doc = "Field `RFEDAT` writer - Internal. Only to be used through TI provided API."]
pub type RfedatW<'a, REG> = crate::BitWriter<'a, REG, Rfedat>;
impl<'a, REG> RfedatW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rfedat::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rfedat::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbecmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pbecmd> for bool {
    #[inline(always)]
    fn from(variant: Pbecmd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBECMD` reader - Internal. Only to be used through TI provided API."]
pub type PbecmdR = crate::BitReader<Pbecmd>;
impl PbecmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbecmd {
        match self.bits {
            true => Pbecmd::En,
            false => Pbecmd::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbecmd::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbecmd::Dis
    }
}
#[doc = "Field `PBECMD` writer - Internal. Only to be used through TI provided API."]
pub type PbecmdW<'a, REG> = crate::BitWriter<'a, REG, Pbecmd>;
impl<'a, REG> PbecmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbecmd::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbecmd::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pbedat> for bool {
    #[inline(always)]
    fn from(variant: Pbedat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEDAT` reader - Internal. Only to be used through TI provided API."]
pub type PbedatR = crate::BitReader<Pbedat>;
impl PbedatR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbedat {
        match self.bits {
            true => Pbedat::En,
            false => Pbedat::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbedat::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbedat::Dis
    }
}
#[doc = "Field `PBEDAT` writer - Internal. Only to be used through TI provided API."]
pub type PbedatW<'a, REG> = crate::BitWriter<'a, REG, Pbedat>;
impl<'a, REG> PbedatW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbedat::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbedat::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preambledone {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Preambledone> for bool {
    #[inline(always)]
    fn from(variant: Preambledone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PREAMBLEDONE` reader - Internal. Only to be used through TI provided API."]
pub type PreambledoneR = crate::BitReader<Preambledone>;
impl PreambledoneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Preambledone {
        match self.bits {
            true => Preambledone::En,
            false => Preambledone::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Preambledone::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Preambledone::Dis
    }
}
#[doc = "Field `PREAMBLEDONE` writer - Internal. Only to be used through TI provided API."]
pub type PreambledoneW<'a, REG> = crate::BitWriter<'a, REG, Preambledone>;
impl<'a, REG> PreambledoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Preambledone::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Preambledone::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clkenbaud {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Clkenbaud> for bool {
    #[inline(always)]
    fn from(variant: Clkenbaud) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLKENBAUD` reader - Internal. Only to be used through TI provided API."]
pub type ClkenbaudR = crate::BitReader<Clkenbaud>;
impl ClkenbaudR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clkenbaud {
        match self.bits {
            true => Clkenbaud::En,
            false => Clkenbaud::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Clkenbaud::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Clkenbaud::Dis
    }
}
#[doc = "Field `CLKENBAUD` writer - Internal. Only to be used through TI provided API."]
pub type ClkenbaudW<'a, REG> = crate::BitWriter<'a, REG, Clkenbaud>;
impl<'a, REG> ClkenbaudW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Clkenbaud::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Clkenbaud::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifowready {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fifowready> for bool {
    #[inline(always)]
    fn from(variant: Fifowready) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFOWREADY` reader - Internal. Only to be used through TI provided API."]
pub type FifowreadyR = crate::BitReader<Fifowready>;
impl FifowreadyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fifowready {
        match self.bits {
            true => Fifowready::En,
            false => Fifowready::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fifowready::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fifowready::Dis
    }
}
#[doc = "Field `FIFOWREADY` writer - Internal. Only to be used through TI provided API."]
pub type FifowreadyW<'a, REG> = crate::BitWriter<'a, REG, Fifowready>;
impl<'a, REG> FifowreadyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowready::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowready::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fiforvalid {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fiforvalid> for bool {
    #[inline(always)]
    fn from(variant: Fiforvalid) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFORVALID` reader - Internal. Only to be used through TI provided API."]
pub type FiforvalidR = crate::BitReader<Fiforvalid>;
impl FiforvalidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fiforvalid {
        match self.bits {
            true => Fiforvalid::En,
            false => Fiforvalid::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fiforvalid::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fiforvalid::Dis
    }
}
#[doc = "Field `FIFORVALID` writer - Internal. Only to be used through TI provided API."]
pub type FiforvalidW<'a, REG> = crate::BitWriter<'a, REG, Fiforvalid>;
impl<'a, REG> FiforvalidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fiforvalid::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fiforvalid::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clkenbaudf {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Clkenbaudf> for bool {
    #[inline(always)]
    fn from(variant: Clkenbaudf) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLKENBAUDF` reader - Internal. Only to be used through TI provided API."]
pub type ClkenbaudfR = crate::BitReader<Clkenbaudf>;
impl ClkenbaudfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clkenbaudf {
        match self.bits {
            true => Clkenbaudf::En,
            false => Clkenbaudf::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Clkenbaudf::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Clkenbaudf::Dis
    }
}
#[doc = "Field `CLKENBAUDF` writer - Internal. Only to be used through TI provided API."]
pub type ClkenbaudfW<'a, REG> = crate::BitWriter<'a, REG, Clkenbaudf>;
impl<'a, REG> ClkenbaudfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Clkenbaudf::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Clkenbaudf::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swqusynced {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Swqusynced> for bool {
    #[inline(always)]
    fn from(variant: Swqusynced) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SWQUSYNCED` reader - Internal. Only to be used through TI provided API."]
pub type SwqusyncedR = crate::BitReader<Swqusynced>;
impl SwqusyncedR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Swqusynced {
        match self.bits {
            true => Swqusynced::En,
            false => Swqusynced::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Swqusynced::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Swqusynced::Dis
    }
}
#[doc = "Field `SWQUSYNCED` writer - Internal. Only to be used through TI provided API."]
pub type SwqusyncedW<'a, REG> = crate::BitWriter<'a, REG, Swqusynced>;
impl<'a, REG> SwqusyncedW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Swqusynced::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Swqusynced::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swqufalsesync {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Swqufalsesync> for bool {
    #[inline(always)]
    fn from(variant: Swqufalsesync) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SWQUFALSESYNC` reader - Internal. Only to be used through TI provided API."]
pub type SwqufalsesyncR = crate::BitReader<Swqufalsesync>;
impl SwqufalsesyncR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Swqufalsesync {
        match self.bits {
            true => Swqufalsesync::En,
            false => Swqufalsesync::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Swqufalsesync::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Swqufalsesync::Dis
    }
}
#[doc = "Field `SWQUFALSESYNC` writer - Internal. Only to be used through TI provided API."]
pub type SwqufalsesyncW<'a, REG> = crate::BitWriter<'a, REG, Swqufalsesync>;
impl<'a, REG> SwqufalsesyncW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Swqufalsesync::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Swqufalsesync::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rstop {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<S2rstop> for bool {
    #[inline(always)]
    fn from(variant: S2rstop) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S2RSTOP` reader - Internal. Only to be used through TI provided API."]
pub type S2rstopR = crate::BitReader<S2rstop>;
impl S2rstopR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> S2rstop {
        match self.bits {
            true => S2rstop::En,
            false => S2rstop::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == S2rstop::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == S2rstop::Dis
    }
}
#[doc = "Field `S2RSTOP` writer - Internal. Only to be used through TI provided API."]
pub type S2rstopW<'a, REG> = crate::BitWriter<'a, REG, S2rstop>;
impl<'a, REG> S2rstopW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(S2rstop::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(S2rstop::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refclk {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Refclk> for bool {
    #[inline(always)]
    fn from(variant: Refclk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `REFCLK` reader - Internal. Only to be used through TI provided API."]
pub type RefclkR = crate::BitReader<Refclk>;
impl RefclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Refclk {
        match self.bits {
            true => Refclk::En,
            false => Refclk::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Refclk::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Refclk::Dis
    }
}
#[doc = "Field `REFCLK` writer - Internal. Only to be used through TI provided API."]
pub type RefclkW<'a, REG> = crate::BitWriter<'a, REG, Refclk>;
impl<'a, REG> RefclkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Dis)
    }
}
#[doc = "Field `COHRUPD` reader - Internal. Only to be used through TI provided API."]
pub type CohrupdR = crate::BitReader;
#[doc = "Field `COHRUPD` writer - Internal. Only to be used through TI provided API."]
pub type CohrupdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COHRBUF` reader - Internal. Only to be used through TI provided API."]
pub type CohrbufR = crate::BitReader;
#[doc = "Field `COHRBUF` writer - Internal. Only to be used through TI provided API."]
pub type CohrbufW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COHRFSM` reader - Internal. Only to be used through TI provided API."]
pub type CohrfsmR = crate::BitReader;
#[doc = "Field `COHRFSM` writer - Internal. Only to be used through TI provided API."]
pub type CohrfsmW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmapi(&self) -> MdmapiR {
        MdmapiR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timer(&self) -> TimerR {
        TimerR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clken4baud(&self) -> Clken4baudR {
        Clken4baudR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifounfl(&self) -> FifounflR {
        FifounflR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifoovfl(&self) -> FifoovflR {
        FifoovflR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfecmd(&self) -> RfecmdR {
        RfecmdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn counter(&self) -> CounterR {
        CounterR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifowr(&self) -> FifowrR {
        FifowrR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systimevt0(&self) -> Systimevt0R {
        Systimevt0R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systimevt1(&self) -> Systimevt1R {
        Systimevt1R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systimevt2(&self) -> Systimevt2R {
        Systimevt2R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn frac(&self) -> FracR {
        FracR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bdec(&self) -> BdecR {
        BdecR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfedat(&self) -> RfedatR {
        RfedatR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbecmd(&self) -> PbecmdR {
        PbecmdR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbedat(&self) -> PbedatR {
        PbedatR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn preambledone(&self) -> PreambledoneR {
        PreambledoneR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clkenbaud(&self) -> ClkenbaudR {
        ClkenbaudR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifowready(&self) -> FifowreadyR {
        FifowreadyR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fiforvalid(&self) -> FiforvalidR {
        FiforvalidR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clkenbaudf(&self) -> ClkenbaudfR {
        ClkenbaudfR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swqusynced(&self) -> SwqusyncedR {
        SwqusyncedR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swqufalsesync(&self) -> SwqufalsesyncR {
        SwqufalsesyncR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s2rstop(&self) -> S2rstopR {
        S2rstopR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refclk(&self) -> RefclkR {
        RefclkR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cohrupd(&self) -> CohrupdR {
        CohrupdR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cohrbuf(&self) -> CohrbufR {
        CohrbufR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cohrfsm(&self) -> CohrfsmR {
        CohrfsmR::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmapi(&mut self) -> MdmapiW<Evtmsk1Evtmsk0Spec> {
        MdmapiW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timer(&mut self) -> TimerW<Evtmsk1Evtmsk0Spec> {
        TimerW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clken4baud(&mut self) -> Clken4baudW<Evtmsk1Evtmsk0Spec> {
        Clken4baudW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fifounfl(&mut self) -> FifounflW<Evtmsk1Evtmsk0Spec> {
        FifounflW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fifoovfl(&mut self) -> FifoovflW<Evtmsk1Evtmsk0Spec> {
        FifoovflW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfecmd(&mut self) -> RfecmdW<Evtmsk1Evtmsk0Spec> {
        RfecmdW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn counter(&mut self) -> CounterW<Evtmsk1Evtmsk0Spec> {
        CounterW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fifowr(&mut self) -> FifowrW<Evtmsk1Evtmsk0Spec> {
        FifowrW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systimevt0(&mut self) -> Systimevt0W<Evtmsk1Evtmsk0Spec> {
        Systimevt0W::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systimevt1(&mut self) -> Systimevt1W<Evtmsk1Evtmsk0Spec> {
        Systimevt1W::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systimevt2(&mut self) -> Systimevt2W<Evtmsk1Evtmsk0Spec> {
        Systimevt2W::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn frac(&mut self) -> FracW<Evtmsk1Evtmsk0Spec> {
        FracW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bdec(&mut self) -> BdecW<Evtmsk1Evtmsk0Spec> {
        BdecW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfedat(&mut self) -> RfedatW<Evtmsk1Evtmsk0Spec> {
        RfedatW::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbecmd(&mut self) -> PbecmdW<Evtmsk1Evtmsk0Spec> {
        PbecmdW::new(self, 14)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbedat(&mut self) -> PbedatW<Evtmsk1Evtmsk0Spec> {
        PbedatW::new(self, 15)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn preambledone(&mut self) -> PreambledoneW<Evtmsk1Evtmsk0Spec> {
        PreambledoneW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clkenbaud(&mut self) -> ClkenbaudW<Evtmsk1Evtmsk0Spec> {
        ClkenbaudW::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fifowready(&mut self) -> FifowreadyW<Evtmsk1Evtmsk0Spec> {
        FifowreadyW::new(self, 18)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fiforvalid(&mut self) -> FiforvalidW<Evtmsk1Evtmsk0Spec> {
        FiforvalidW::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clkenbaudf(&mut self) -> ClkenbaudfW<Evtmsk1Evtmsk0Spec> {
        ClkenbaudfW::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swqusynced(&mut self) -> SwqusyncedW<Evtmsk1Evtmsk0Spec> {
        SwqusyncedW::new(self, 21)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swqufalsesync(&mut self) -> SwqufalsesyncW<Evtmsk1Evtmsk0Spec> {
        SwqufalsesyncW::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s2rstop(&mut self) -> S2rstopW<Evtmsk1Evtmsk0Spec> {
        S2rstopW::new(self, 23)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn refclk(&mut self) -> RefclkW<Evtmsk1Evtmsk0Spec> {
        RefclkW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohrupd(&mut self) -> CohrupdW<Evtmsk1Evtmsk0Spec> {
        CohrupdW::new(self, 25)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohrbuf(&mut self) -> CohrbufW<Evtmsk1Evtmsk0Spec> {
        CohrbufW::new(self, 26)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohrfsm(&mut self) -> CohrfsmW<Evtmsk1Evtmsk0Spec> {
        CohrfsmW::new(self, 27)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk1_evtmsk0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk1_evtmsk0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtmsk1Evtmsk0Spec;
impl crate::RegisterSpec for Evtmsk1Evtmsk0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtmsk1_evtmsk0::R`](R) reader structure"]
impl crate::Readable for Evtmsk1Evtmsk0Spec {}
#[doc = "`write(|w| ..)` method takes [`evtmsk1_evtmsk0::W`](W) writer structure"]
impl crate::Writable for Evtmsk1Evtmsk0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTMSK1_EVTMSK0 to value 0"]
impl crate::Resettable for Evtmsk1Evtmsk0Spec {
    const RESET_VALUE: u32 = 0;
}
