#[doc = "Register `EVTCLR1` writer"]
pub type W = crate::W<Evtclr1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preambledone {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Preambledone> for bool {
    #[inline(always)]
    fn from(variant: Preambledone) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Preambledone::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Preambledone::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clkenbaud {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Clkenbaud> for bool {
    #[inline(always)]
    fn from(variant: Clkenbaud) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Clkenbaud::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Clkenbaud::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifowready {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Fifowready> for bool {
    #[inline(always)]
    fn from(variant: Fifowready) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowready::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowready::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fiforvalid {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Fiforvalid> for bool {
    #[inline(always)]
    fn from(variant: Fiforvalid) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Fiforvalid::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Fiforvalid::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clkenbaudf {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Clkenbaudf> for bool {
    #[inline(always)]
    fn from(variant: Clkenbaudf) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Clkenbaudf::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Clkenbaudf::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swqusynced {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Swqusynced> for bool {
    #[inline(always)]
    fn from(variant: Swqusynced) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Swqusynced::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Swqusynced::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swqufalsesync {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Swqufalsesync> for bool {
    #[inline(always)]
    fn from(variant: Swqufalsesync) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Swqufalsesync::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Swqufalsesync::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rstop {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<S2rstop> for bool {
    #[inline(always)]
    fn from(variant: S2rstop) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(S2rstop::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(S2rstop::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refclk {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Refclk> for bool {
    #[inline(always)]
    fn from(variant: Refclk) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Retain)
    }
}
#[doc = "Field `COHRUPD` writer - Internal. Only to be used through TI provided API."]
pub type CohrupdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COHRBUF` writer - Internal. Only to be used through TI provided API."]
pub type CohrbufW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COHRFSM` writer - Internal. Only to be used through TI provided API."]
pub type CohrfsmW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn preambledone(&mut self) -> PreambledoneW<Evtclr1Spec> {
        PreambledoneW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clkenbaud(&mut self) -> ClkenbaudW<Evtclr1Spec> {
        ClkenbaudW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fifowready(&mut self) -> FifowreadyW<Evtclr1Spec> {
        FifowreadyW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fiforvalid(&mut self) -> FiforvalidW<Evtclr1Spec> {
        FiforvalidW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clkenbaudf(&mut self) -> ClkenbaudfW<Evtclr1Spec> {
        ClkenbaudfW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swqusynced(&mut self) -> SwqusyncedW<Evtclr1Spec> {
        SwqusyncedW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swqufalsesync(&mut self) -> SwqufalsesyncW<Evtclr1Spec> {
        SwqufalsesyncW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s2rstop(&mut self) -> S2rstopW<Evtclr1Spec> {
        S2rstopW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn refclk(&mut self) -> RefclkW<Evtclr1Spec> {
        RefclkW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohrupd(&mut self) -> CohrupdW<Evtclr1Spec> {
        CohrupdW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohrbuf(&mut self) -> CohrbufW<Evtclr1Spec> {
        CohrbufW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohrfsm(&mut self) -> CohrfsmW<Evtclr1Spec> {
        CohrfsmW::new(self, 11)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtclr1Spec;
impl crate::RegisterSpec for Evtclr1Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`evtclr1::W`](W) writer structure"]
impl crate::Writable for Evtclr1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTCLR1 to value 0"]
impl crate::Resettable for Evtclr1Spec {
    const RESET_VALUE: u32 = 0;
}
