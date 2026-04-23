#[doc = "Register `EVTCLR0` writer"]
pub type W = crate::W<Evtclr0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmapi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Mdmapi> for bool {
    #[inline(always)]
    fn from(variant: Mdmapi) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmapi::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmapi::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Timer::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Timer::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clken4baud {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Clken4baud> for bool {
    #[inline(always)]
    fn from(variant: Clken4baud) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Clken4baud::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Clken4baud::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifounfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Fifounfl> for bool {
    #[inline(always)]
    fn from(variant: Fifounfl) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Fifounfl::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Fifounfl::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifoovfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Fifoovfl> for bool {
    #[inline(always)]
    fn from(variant: Fifoovfl) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Fifoovfl::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Fifoovfl::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfecmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Rfecmd> for bool {
    #[inline(always)]
    fn from(variant: Rfecmd) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmd::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmd::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counter {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Counter::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Counter::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifowr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Fifowr> for bool {
    #[inline(always)]
    fn from(variant: Fifowr) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowr::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowr::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systimevt0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Systimevt0> for bool {
    #[inline(always)]
    fn from(variant: Systimevt0) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt0::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt0::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systimevt1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Systimevt1> for bool {
    #[inline(always)]
    fn from(variant: Systimevt1) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt1::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt1::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systimevt2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Systimevt2> for bool {
    #[inline(always)]
    fn from(variant: Systimevt2) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt2::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Systimevt2::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frac {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Frac> for bool {
    #[inline(always)]
    fn from(variant: Frac) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Frac::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Frac::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bdec {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Bdec> for bool {
    #[inline(always)]
    fn from(variant: Bdec) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Bdec::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Bdec::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Rfedat> for bool {
    #[inline(always)]
    fn from(variant: Rfedat) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Rfedat::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Rfedat::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbecmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbecmd> for bool {
    #[inline(always)]
    fn from(variant: Pbecmd) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbecmd::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbecmd::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbedat> for bool {
    #[inline(always)]
    fn from(variant: Pbedat) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbedat::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbedat::Retain)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmapi(&mut self) -> MdmapiW<Evtclr0Spec> {
        MdmapiW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timer(&mut self) -> TimerW<Evtclr0Spec> {
        TimerW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clken4baud(&mut self) -> Clken4baudW<Evtclr0Spec> {
        Clken4baudW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fifounfl(&mut self) -> FifounflW<Evtclr0Spec> {
        FifounflW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fifoovfl(&mut self) -> FifoovflW<Evtclr0Spec> {
        FifoovflW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfecmd(&mut self) -> RfecmdW<Evtclr0Spec> {
        RfecmdW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn counter(&mut self) -> CounterW<Evtclr0Spec> {
        CounterW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fifowr(&mut self) -> FifowrW<Evtclr0Spec> {
        FifowrW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systimevt0(&mut self) -> Systimevt0W<Evtclr0Spec> {
        Systimevt0W::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systimevt1(&mut self) -> Systimevt1W<Evtclr0Spec> {
        Systimevt1W::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systimevt2(&mut self) -> Systimevt2W<Evtclr0Spec> {
        Systimevt2W::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn frac(&mut self) -> FracW<Evtclr0Spec> {
        FracW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bdec(&mut self) -> BdecW<Evtclr0Spec> {
        BdecW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfedat(&mut self) -> RfedatW<Evtclr0Spec> {
        RfedatW::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbecmd(&mut self) -> PbecmdW<Evtclr0Spec> {
        PbecmdW::new(self, 14)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbedat(&mut self) -> PbedatW<Evtclr0Spec> {
        PbedatW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtclr0Spec;
impl crate::RegisterSpec for Evtclr0Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`evtclr0::W`](W) writer structure"]
impl crate::Writable for Evtclr0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTCLR0 to value 0"]
impl crate::Resettable for Evtclr0Spec {
    const RESET_VALUE: u32 = 0;
}
