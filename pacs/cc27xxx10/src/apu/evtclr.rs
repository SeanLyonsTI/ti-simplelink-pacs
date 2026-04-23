#[doc = "Register `EVTCLR` writer"]
pub type W = crate::W<EvtclrSpec>;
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
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn api(&mut self) -> ApiW<EvtclrSpec> {
        ApiW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timer(&mut self) -> TimerW<EvtclrSpec> {
        TimerW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn counter(&mut self) -> CounterW<EvtclrSpec> {
        CounterW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lsepullfinish(&mut self) -> LsepullfinishW<EvtclrSpec> {
        LsepullfinishW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lsepushfinish(&mut self) -> LsepushfinishW<EvtclrSpec> {
        LsepushfinishW::new(self, 4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EvtclrSpec;
impl crate::RegisterSpec for EvtclrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`evtclr::W`](W) writer structure"]
impl crate::Writable for EvtclrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTCLR to value 0"]
impl crate::Resettable for EvtclrSpec {
    const RESET_VALUE: u32 = 0;
}
