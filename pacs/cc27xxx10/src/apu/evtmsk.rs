#[doc = "Register `EVTMSK` reader"]
pub type R = crate::R<EvtmskSpec>;
#[doc = "Register `EVTMSK` writer"]
pub type W = crate::W<EvtmskSpec>;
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
#[doc = "Field `API` writer - Internal. Only to be used through TI provided API."]
pub type ApiW<'a, REG> = crate::BitWriter<'a, REG, Api>;
impl<'a, REG> ApiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Api::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Api::Zero)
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
#[doc = "Field `TIMER` writer - Internal. Only to be used through TI provided API."]
pub type TimerW<'a, REG> = crate::BitWriter<'a, REG, Timer>;
impl<'a, REG> TimerW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Timer::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Timer::Zero)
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
#[doc = "Field `COUNTER` writer - Internal. Only to be used through TI provided API."]
pub type CounterW<'a, REG> = crate::BitWriter<'a, REG, Counter>;
impl<'a, REG> CounterW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Counter::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Counter::Zero)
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
#[doc = "Field `LSEPULLFINISH` writer - Internal. Only to be used through TI provided API."]
pub type LsepullfinishW<'a, REG> = crate::BitWriter<'a, REG, Lsepullfinish>;
impl<'a, REG> LsepullfinishW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Lsepullfinish::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Lsepullfinish::Zero)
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
#[doc = "Field `LSEPUSHFINISH` writer - Internal. Only to be used through TI provided API."]
pub type LsepushfinishW<'a, REG> = crate::BitWriter<'a, REG, Lsepushfinish>;
impl<'a, REG> LsepushfinishW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Lsepushfinish::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Lsepushfinish::Zero)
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
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn api(&mut self) -> ApiW<EvtmskSpec> {
        ApiW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timer(&mut self) -> TimerW<EvtmskSpec> {
        TimerW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn counter(&mut self) -> CounterW<EvtmskSpec> {
        CounterW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lsepullfinish(&mut self) -> LsepullfinishW<EvtmskSpec> {
        LsepullfinishW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lsepushfinish(&mut self) -> LsepushfinishW<EvtmskSpec> {
        LsepushfinishW::new(self, 4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EvtmskSpec;
impl crate::RegisterSpec for EvtmskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtmsk::R`](R) reader structure"]
impl crate::Readable for EvtmskSpec {}
#[doc = "`write(|w| ..)` method takes [`evtmsk::W`](W) writer structure"]
impl crate::Writable for EvtmskSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTMSK to value 0"]
impl crate::Resettable for EvtmskSpec {
    const RESET_VALUE: u32 = 0;
}
