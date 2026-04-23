#[doc = "Register `EVT` reader"]
pub type R = crate::R<EvtSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Api {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Api> for bool {
    #[inline(always)]
    fn from(variant: Api) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `API` reader - Internal. Only to be used through TI provided API."]
pub type ApiR = crate::BitReader<Api>;
impl ApiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Api {
        match self.bits {
            true => Api::One,
            false => Api::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Api::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Api::Zero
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
pub enum Lsepullfinish {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Lsepullfinish> for bool {
    #[inline(always)]
    fn from(variant: Lsepullfinish) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LSEPULLFINISH` reader - Internal. Only to be used through TI provided API."]
pub type LsepullfinishR = crate::BitReader<Lsepullfinish>;
impl LsepullfinishR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lsepullfinish {
        match self.bits {
            true => Lsepullfinish::One,
            false => Lsepullfinish::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Lsepullfinish::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Lsepullfinish::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lsepushfinish {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Lsepushfinish> for bool {
    #[inline(always)]
    fn from(variant: Lsepushfinish) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LSEPUSHFINISH` reader - Internal. Only to be used through TI provided API."]
pub type LsepushfinishR = crate::BitReader<Lsepushfinish>;
impl LsepushfinishR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lsepushfinish {
        match self.bits {
            true => Lsepushfinish::One,
            false => Lsepushfinish::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Lsepushfinish::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Lsepushfinish::Zero
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn api(&self) -> ApiR {
        ApiR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timer(&self) -> TimerR {
        TimerR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn counter(&self) -> CounterR {
        CounterR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lsepullfinish(&self) -> LsepullfinishR {
        LsepullfinishR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lsepushfinish(&self) -> LsepushfinishR {
        LsepushfinishR::new(((self.bits >> 4) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EvtSpec;
impl crate::RegisterSpec for EvtSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evt::R`](R) reader structure"]
impl crate::Readable for EvtSpec {}
#[doc = "`reset()` method sets EVT to value 0"]
impl crate::Resettable for EvtSpec {
    const RESET_VALUE: u32 = 0;
}
