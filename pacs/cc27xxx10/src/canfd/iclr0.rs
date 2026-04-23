#[doc = "Register `ICLR0` writer"]
pub type W = crate::W<Iclr0Spec>;
#[doc = "Clears MCAN Interrupt Line 0 interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intl0 {
    #[doc = "1: Clears the Event"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<Intl0> for bool {
    #[inline(always)]
    fn from(variant: Intl0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INTL0` writer - Clears MCAN Interrupt Line 0 interrupt in RIS0."]
pub type Intl0W<'a, REG> = crate::BitWriter<'a, REG, Intl0>;
impl<'a, REG> Intl0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clears the Event"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Intl0::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Intl0::NoEffect)
    }
}
#[doc = "Clears MCAN Interrupt Line 1 interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intl1 {
    #[doc = "1: Clears the Event"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<Intl1> for bool {
    #[inline(always)]
    fn from(variant: Intl1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INTL1` writer - Clears MCAN Interrupt Line 1 interrupt in RIS0."]
pub type Intl1W<'a, REG> = crate::BitWriter<'a, REG, Intl1>;
impl<'a, REG> Intl1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clears the Event"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Intl1::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Intl1::NoEffect)
    }
}
#[doc = "Clears Message RAM SEC interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sec {
    #[doc = "1: Clears the Event"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<Sec> for bool {
    #[inline(always)]
    fn from(variant: Sec) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEC` writer - Clears Message RAM SEC interrupt in RIS0."]
pub type SecW<'a, REG> = crate::BitWriter<'a, REG, Sec>;
impl<'a, REG> SecW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clears the Event"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Sec::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Sec::NoEffect)
    }
}
#[doc = "Clears Message RAM DED interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ded {
    #[doc = "1: Clears the Event"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<Ded> for bool {
    #[inline(always)]
    fn from(variant: Ded) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DED` writer - Clears Message RAM DED interrupt in RIS0."]
pub type DedW<'a, REG> = crate::BitWriter<'a, REG, Ded>;
impl<'a, REG> DedW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clears the Event"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Ded::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Ded::NoEffect)
    }
}
#[doc = "Clears External Time stamp counter Overflow in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtTsOrWake {
    #[doc = "1: Clears the Event"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<ExtTsOrWake> for bool {
    #[inline(always)]
    fn from(variant: ExtTsOrWake) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EXT_TS_OR_WAKE` writer - Clears External Time stamp counter Overflow in RIS0."]
pub type ExtTsOrWakeW<'a, REG> = crate::BitWriter<'a, REG, ExtTsOrWake>;
impl<'a, REG> ExtTsOrWakeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clears the Event"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(ExtTsOrWake::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(ExtTsOrWake::NoEffect)
    }
}
#[doc = "Clears Filter Event 2 interrupt in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fe2 {
    #[doc = "1: Clears the Event"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<Fe2> for bool {
    #[inline(always)]
    fn from(variant: Fe2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FE2` writer - Clears Filter Event 2 interrupt in RIS0."]
pub type Fe2W<'a, REG> = crate::BitWriter<'a, REG, Fe2>;
impl<'a, REG> Fe2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clears the Event"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Fe2::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Fe2::NoEffect)
    }
}
#[doc = "Clears DMA DONE interrupt for DMA channel 0 in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaDone0 {
    #[doc = "1: Clears the Event"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<DmaDone0> for bool {
    #[inline(always)]
    fn from(variant: DmaDone0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA_DONE0` writer - Clears DMA DONE interrupt for DMA channel 0 in RIS0."]
pub type DmaDone0W<'a, REG> = crate::BitWriter<'a, REG, DmaDone0>;
impl<'a, REG> DmaDone0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clears the Event"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone0::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone0::NoEffect)
    }
}
#[doc = "Clears DMA DONE interrupt for DMA channel 1 in RIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaDone1 {
    #[doc = "1: Clears the Event"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    NoEffect = 0,
}
impl From<DmaDone1> for bool {
    #[inline(always)]
    fn from(variant: DmaDone1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA_DONE1` writer - Clears DMA DONE interrupt for DMA channel 1 in RIS0."]
pub type DmaDone1W<'a, REG> = crate::BitWriter<'a, REG, DmaDone1>;
impl<'a, REG> DmaDone1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clears the Event"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone1::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone1::NoEffect)
    }
}
impl W {
    #[doc = "Bit 0 - Clears MCAN Interrupt Line 0 interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn intl0(&mut self) -> Intl0W<Iclr0Spec> {
        Intl0W::new(self, 0)
    }
    #[doc = "Bit 1 - Clears MCAN Interrupt Line 1 interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn intl1(&mut self) -> Intl1W<Iclr0Spec> {
        Intl1W::new(self, 1)
    }
    #[doc = "Bit 2 - Clears Message RAM SEC interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn sec(&mut self) -> SecW<Iclr0Spec> {
        SecW::new(self, 2)
    }
    #[doc = "Bit 3 - Clears Message RAM DED interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn ded(&mut self) -> DedW<Iclr0Spec> {
        DedW::new(self, 3)
    }
    #[doc = "Bit 4 - Clears External Time stamp counter Overflow in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn ext_ts_or_wake(&mut self) -> ExtTsOrWakeW<Iclr0Spec> {
        ExtTsOrWakeW::new(self, 4)
    }
    #[doc = "Bit 5 - Clears Filter Event 2 interrupt in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn fe2(&mut self) -> Fe2W<Iclr0Spec> {
        Fe2W::new(self, 5)
    }
    #[doc = "Bit 6 - Clears DMA DONE interrupt for DMA channel 0 in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn dma_done0(&mut self) -> DmaDone0W<Iclr0Spec> {
        DmaDone0W::new(self, 6)
    }
    #[doc = "Bit 7 - Clears DMA DONE interrupt for DMA channel 1 in RIS0."]
    #[inline(always)]
    #[must_use]
    pub fn dma_done1(&mut self) -> DmaDone1W<Iclr0Spec> {
        DmaDone1W::new(self, 7)
    }
}
#[doc = "Interrupt clear. Write a 1 to clear corresponding Interrupt.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iclr0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Iclr0Spec;
impl crate::RegisterSpec for Iclr0Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`iclr0::W`](W) writer structure"]
impl crate::Writable for Iclr0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ICLR0 to value 0"]
impl crate::Resettable for Iclr0Spec {
    const RESET_VALUE: u32 = 0;
}
