#[doc = "Register `EVT1_EVT0` reader"]
pub type R = crate::R<Evt1Evt0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmapi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Mdmapi::One,
            false => Mdmapi::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Mdmapi::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Mdmapi::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Timer::One,
            false => Timer::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Timer::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Timer::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clken4baud {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Clken4baud::One,
            false => Clken4baud::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Clken4baud::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Clken4baud::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifounfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Fifounfl::One,
            false => Fifounfl::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Fifounfl::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Fifounfl::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifoovfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Fifoovfl::One,
            false => Fifoovfl::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Fifoovfl::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Fifoovfl::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfecmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Rfecmd::One,
            false => Rfecmd::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Rfecmd::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rfecmd::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counter {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Counter::One,
            false => Counter::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Counter::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Counter::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifowr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Fifowr::One,
            false => Fifowr::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Fifowr::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Fifowr::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systimevt0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Systimevt0::One,
            false => Systimevt0::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Systimevt0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Systimevt0::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systimevt1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Systimevt1::One,
            false => Systimevt1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Systimevt1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Systimevt1::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systimevt2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Systimevt2::One,
            false => Systimevt2::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Systimevt2::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Systimevt2::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frac {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Frac::One,
            false => Frac::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Frac::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Frac::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bdec {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Bdec::One,
            false => Bdec::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Bdec::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Bdec::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Rfedat::One,
            false => Rfedat::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Rfedat::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rfedat::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbecmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Pbecmd::One,
            false => Pbecmd::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbecmd::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbecmd::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Pbedat::One,
            false => Pbedat::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbedat::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbedat::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preambledone {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Preambledone::One,
            false => Preambledone::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Preambledone::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Preambledone::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clkenbaud {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Clkenbaud::One,
            false => Clkenbaud::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Clkenbaud::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Clkenbaud::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifowready {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Fifowready::One,
            false => Fifowready::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Fifowready::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Fifowready::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fiforvalid {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Fiforvalid::One,
            false => Fiforvalid::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Fiforvalid::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Fiforvalid::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clkenbaudf {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Clkenbaudf::One,
            false => Clkenbaudf::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Clkenbaudf::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Clkenbaudf::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swqusynced {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Swqusynced::One,
            false => Swqusynced::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Swqusynced::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Swqusynced::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swqufalsesync {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Swqufalsesync::One,
            false => Swqufalsesync::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Swqufalsesync::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Swqufalsesync::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rstop {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => S2rstop::One,
            false => S2rstop::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == S2rstop::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == S2rstop::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refclk {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            true => Refclk::One,
            false => Refclk::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Refclk::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Refclk::Zero
    }
}
#[doc = "Field `COHRUPD` reader - Internal. Only to be used through TI provided API."]
pub type CohrupdR = crate::BitReader;
#[doc = "Field `COHRBUF` reader - Internal. Only to be used through TI provided API."]
pub type CohrbufR = crate::BitReader;
#[doc = "Field `COHRFSM` reader - Internal. Only to be used through TI provided API."]
pub type CohrfsmR = crate::BitReader;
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
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt1_evt0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evt1Evt0Spec;
impl crate::RegisterSpec for Evt1Evt0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evt1_evt0::R`](R) reader structure"]
impl crate::Readable for Evt1Evt0Spec {}
#[doc = "`reset()` method sets EVT1_EVT0 to value 0"]
impl crate::Resettable for Evt1Evt0Spec {
    const RESET_VALUE: u32 = 0;
}
