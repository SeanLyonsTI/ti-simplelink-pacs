#[doc = "Register `ISET0` writer"]
pub type W = crate::W<Iset0Spec>;
#[doc = "Sets MCAN Interrupt Line 0 interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intl0 {
    #[doc = "1: Sets interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<Intl0> for bool {
    #[inline(always)]
    fn from(variant: Intl0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INTL0` writer - Sets MCAN Interrupt Line 0 interrupt in RIS0."]
pub type Intl0W<'a, REG> = crate::BitWriter<'a, REG, Intl0>;
impl<'a, REG> Intl0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Sets interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Intl0::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Intl0::NoEffect)
    }
}
#[doc = "Sets MCAN Interrupt Line 1 interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intl1 {
    #[doc = "1: Sets interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<Intl1> for bool {
    #[inline(always)]
    fn from(variant: Intl1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INTL1` writer - Sets MCAN Interrupt Line 1 interrupt in RIS0."]
pub type Intl1W<'a, REG> = crate::BitWriter<'a, REG, Intl1>;
impl<'a, REG> Intl1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Sets interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Intl1::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Intl1::NoEffect)
    }
}
#[doc = "Sets Message RAM SEC interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sec {
    #[doc = "1: Sets interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<Sec> for bool {
    #[inline(always)]
    fn from(variant: Sec) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEC` writer - Sets Message RAM SEC interrupt in RIS0."]
pub type SecW<'a, REG> = crate::BitWriter<'a, REG, Sec>;
impl<'a, REG> SecW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Sets interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Sec::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Sec::NoEffect)
    }
}
#[doc = "Sets Message RAM DED interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ded {
    #[doc = "1: Sets interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<Ded> for bool {
    #[inline(always)]
    fn from(variant: Ded) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DED` writer - Sets Message RAM DED interrupt in RIS0."]
pub type DedW<'a, REG> = crate::BitWriter<'a, REG, Ded>;
impl<'a, REG> DedW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Sets interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Ded::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Ded::NoEffect)
    }
}
#[doc = "Sets External Time stamp counter Overflow interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtTsOrWake {
    #[doc = "1: Sets interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<ExtTsOrWake> for bool {
    #[inline(always)]
    fn from(variant: ExtTsOrWake) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EXT_TS_OR_WAKE` writer - Sets External Time stamp counter Overflow interrupt in RIS0."]
pub type ExtTsOrWakeW<'a, REG> = crate::BitWriter<'a, REG, ExtTsOrWake>;
impl<'a, REG> ExtTsOrWakeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Sets interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(ExtTsOrWake::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(ExtTsOrWake::NoEffect)
    }
}
#[doc = "Sets Filter event 2 interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fe2 {
    #[doc = "1: Sets interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<Fe2> for bool {
    #[inline(always)]
    fn from(variant: Fe2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FE2` writer - Sets Filter event 2 interrupt in RIS0."]
pub type Fe2W<'a, REG> = crate::BitWriter<'a, REG, Fe2>;
impl<'a, REG> Fe2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Sets interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Fe2::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Fe2::NoEffect)
    }
}
#[doc = "Sets DMA DONE for DMA channel 0 interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaDone0 {
    #[doc = "1: Sets interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<DmaDone0> for bool {
    #[inline(always)]
    fn from(variant: DmaDone0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA_DONE0` writer - Sets DMA DONE for DMA channel 0 interrupt in RIS0."]
pub type DmaDone0W<'a, REG> = crate::BitWriter<'a, REG, DmaDone0>;
impl<'a, REG> DmaDone0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Sets interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone0::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone0::NoEffect)
    }
}
#[doc = "Sets DMA DONE for DMA channel 1 interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaDone1 {
    #[doc = "1: Sets interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<DmaDone1> for bool {
    #[inline(always)]
    fn from(variant: DmaDone1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA_DONE1` writer - Sets DMA DONE for DMA channel 1 interrupt in RIS0."]
pub type DmaDone1W<'a, REG> = crate::BitWriter<'a, REG, DmaDone1>;
impl<'a, REG> DmaDone1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Sets interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone1::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone1::NoEffect)
    }
}
impl W {
    #[doc = "Bit 0 - Sets MCAN Interrupt Line 0 interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn intl0(&mut self) -> Intl0W<Iset0Spec> {
        Intl0W::new(self, 0)
    }
    #[doc = "Bit 1 - Sets MCAN Interrupt Line 1 interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn intl1(&mut self) -> Intl1W<Iset0Spec> {
        Intl1W::new(self, 1)
    }
    #[doc = "Bit 2 - Sets Message RAM SEC interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn sec(&mut self) -> SecW<Iset0Spec> {
        SecW::new(self, 2)
    }
    #[doc = "Bit 3 - Sets Message RAM DED interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn ded(&mut self) -> DedW<Iset0Spec> {
        DedW::new(self, 3)
    }
    #[doc = "Bit 4 - Sets External Time stamp counter Overflow interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn ext_ts_or_wake(&mut self) -> ExtTsOrWakeW<Iset0Spec> {
        ExtTsOrWakeW::new(self, 4)
    }
    #[doc = "Bit 5 - Sets Filter event 2 interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn fe2(&mut self) -> Fe2W<Iset0Spec> {
        Fe2W::new(self, 5)
    }
    #[doc = "Bit 6 - Sets DMA DONE for DMA channel 0 interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn dma_done0(&mut self) -> DmaDone0W<Iset0Spec> {
        DmaDone0W::new(self, 6)
    }
    #[doc = "Bit 7 - Sets DMA DONE for DMA channel 1 interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn dma_done1(&mut self) -> DmaDone1W<Iset0Spec> {
        DmaDone1W::new(self, 7)
    }
}
#[doc = "Interrupt set. Allows interrupts to be set by software (useful in diagnostics and safety checks). Writing a 1 to a bit in ISET0 will set the event and therefore the related RIS bit also gets set. If the interrupt is enabled through the mask, then the corresponding MIS bit is also set.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iset0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Iset0Spec;
impl crate::RegisterSpec for Iset0Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`iset0::W`](W) writer structure"]
impl crate::Writable for Iset0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ISET0 to value 0"]
impl crate::Resettable for Iset0Spec {
    const RESET_VALUE: u32 = 0;
}
