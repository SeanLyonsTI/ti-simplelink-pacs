#[doc = "Register `ICLR0` writer"]
pub type W = crate::W<Iclr0Spec>;
#[doc = "Clear interrupt flag for MEMRESx overflow.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ovifg {
    #[doc = "1: Interrupt is pending."]
    Clr = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Ovifg> for bool {
    #[inline(always)]
    fn from(variant: Ovifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OVIFG` writer - Clear interrupt flag for MEMRESx overflow."]
pub type OvifgW<'a, REG> = crate::BitWriter<'a, REG, Ovifg>;
impl<'a, REG> OvifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Ovifg::Clr)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Ovifg::NoEffect)
    }
}
#[doc = "Clear interrupt flag for sequence conversion timeout overflow.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tovifg {
    #[doc = "1: Interrupt is pending."]
    Clr = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Tovifg> for bool {
    #[inline(always)]
    fn from(variant: Tovifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOVIFG` writer - Clear interrupt flag for sequence conversion timeout overflow."]
pub type TovifgW<'a, REG> = crate::BitWriter<'a, REG, Tovifg>;
impl<'a, REG> TovifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Tovifg::Clr)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Tovifg::NoEffect)
    }
}
#[doc = "Clear interrupt flag for the MEMRESx result register being higher than the WCHIGHx threshold of the window comparator.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Highifg {
    #[doc = "1: Interrupt is pending."]
    Clr = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Highifg> for bool {
    #[inline(always)]
    fn from(variant: Highifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HIGHIFG` writer - Clear interrupt flag for the MEMRESx result register being higher than the WCHIGHx threshold of the window comparator."]
pub type HighifgW<'a, REG> = crate::BitWriter<'a, REG, Highifg>;
impl<'a, REG> HighifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Highifg::Clr)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Highifg::NoEffect)
    }
}
#[doc = "Clear interrupt flag for the MEMRESx result register being below than the WCLOWx threshold of the window comparator.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lowifg {
    #[doc = "1: Interrupt is pending."]
    Clr = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Lowifg> for bool {
    #[inline(always)]
    fn from(variant: Lowifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOWIFG` writer - Clear interrupt flag for the MEMRESx result register being below than the WCLOWx threshold of the window comparator."]
pub type LowifgW<'a, REG> = crate::BitWriter<'a, REG, Lowifg>;
impl<'a, REG> LowifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Lowifg::Clr)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Lowifg::NoEffect)
    }
}
#[doc = "Clear INIFG in MIS0 register.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inifg {
    #[doc = "1: Interrupt is pending."]
    Clr = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Inifg> for bool {
    #[inline(always)]
    fn from(variant: Inifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INIFG` writer - Clear INIFG in MIS0 register."]
pub type InifgW<'a, REG> = crate::BitWriter<'a, REG, Inifg>;
impl<'a, REG> InifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Inifg::Clr)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Inifg::NoEffect)
    }
}
#[doc = "Clear interrupt flag for DMADONE.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmadone {
    #[doc = "1: Interrupt is pending."]
    Clr = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Dmadone> for bool {
    #[inline(always)]
    fn from(variant: Dmadone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMADONE` writer - Clear interrupt flag for DMADONE."]
pub type DmadoneW<'a, REG> = crate::BitWriter<'a, REG, Dmadone>;
impl<'a, REG> DmadoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dmadone::Clr)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Dmadone::NoEffect)
    }
}
#[doc = "Clear interrupt flag for MEMRESx underflow.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uvifg {
    #[doc = "1: Interrupt is pending."]
    Clr = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Uvifg> for bool {
    #[inline(always)]
    fn from(variant: Uvifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UVIFG` writer - Clear interrupt flag for MEMRESx underflow."]
pub type UvifgW<'a, REG> = crate::BitWriter<'a, REG, Uvifg>;
impl<'a, REG> UvifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Uvifg::Clr)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Uvifg::NoEffect)
    }
}
#[doc = "Clear ASC done flag in RIS.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ascdone {
    #[doc = "1: Interrupt is pending."]
    Clr = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Ascdone> for bool {
    #[inline(always)]
    fn from(variant: Ascdone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ASCDONE` writer - Clear ASC done flag in RIS."]
pub type AscdoneW<'a, REG> = crate::BitWriter<'a, REG, Ascdone>;
impl<'a, REG> AscdoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Ascdone::Clr)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Ascdone::NoEffect)
    }
}
#[doc = "Clear interrupt status for MEMRES0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg0 {
    #[doc = "1: A new data is ready to be read."]
    Clr = 1,
    #[doc = "0: No new data ready."]
    NoEffect = 0,
}
impl From<Memresifg0> for bool {
    #[inline(always)]
    fn from(variant: Memresifg0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG0` writer - Clear interrupt status for MEMRES0."]
pub type Memresifg0W<'a, REG> = crate::BitWriter<'a, REG, Memresifg0>;
impl<'a, REG> Memresifg0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg0::Clr)
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg0::NoEffect)
    }
}
#[doc = "Clear interrupt status for MEMRES1.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg1 {
    #[doc = "1: A new data is ready to be read."]
    Clr = 1,
    #[doc = "0: No new data ready."]
    NoEffect = 0,
}
impl From<Memresifg1> for bool {
    #[inline(always)]
    fn from(variant: Memresifg1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG1` writer - Clear interrupt status for MEMRES1."]
pub type Memresifg1W<'a, REG> = crate::BitWriter<'a, REG, Memresifg1>;
impl<'a, REG> Memresifg1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg1::Clr)
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg1::NoEffect)
    }
}
#[doc = "Clear interrupt status for MEMRES2.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg2 {
    #[doc = "1: A new data is ready to be read."]
    Clr = 1,
    #[doc = "0: No new data ready."]
    NoEffect = 0,
}
impl From<Memresifg2> for bool {
    #[inline(always)]
    fn from(variant: Memresifg2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG2` writer - Clear interrupt status for MEMRES2."]
pub type Memresifg2W<'a, REG> = crate::BitWriter<'a, REG, Memresifg2>;
impl<'a, REG> Memresifg2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg2::Clr)
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg2::NoEffect)
    }
}
#[doc = "Clear interrupt status for MEMRES3.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg3 {
    #[doc = "1: A new data is ready to be read."]
    Clr = 1,
    #[doc = "0: No new data ready."]
    NoEffect = 0,
}
impl From<Memresifg3> for bool {
    #[inline(always)]
    fn from(variant: Memresifg3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG3` writer - Clear interrupt status for MEMRES3."]
pub type Memresifg3W<'a, REG> = crate::BitWriter<'a, REG, Memresifg3>;
impl<'a, REG> Memresifg3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg3::Clr)
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg3::NoEffect)
    }
}
impl W {
    #[doc = "Bit 0 - Clear interrupt flag for MEMRESx overflow."]
    #[inline(always)]
    #[must_use]
    pub fn ovifg(&mut self) -> OvifgW<Iclr0Spec> {
        OvifgW::new(self, 0)
    }
    #[doc = "Bit 1 - Clear interrupt flag for sequence conversion timeout overflow."]
    #[inline(always)]
    #[must_use]
    pub fn tovifg(&mut self) -> TovifgW<Iclr0Spec> {
        TovifgW::new(self, 1)
    }
    #[doc = "Bit 2 - Clear interrupt flag for the MEMRESx result register being higher than the WCHIGHx threshold of the window comparator."]
    #[inline(always)]
    #[must_use]
    pub fn highifg(&mut self) -> HighifgW<Iclr0Spec> {
        HighifgW::new(self, 2)
    }
    #[doc = "Bit 3 - Clear interrupt flag for the MEMRESx result register being below than the WCLOWx threshold of the window comparator."]
    #[inline(always)]
    #[must_use]
    pub fn lowifg(&mut self) -> LowifgW<Iclr0Spec> {
        LowifgW::new(self, 3)
    }
    #[doc = "Bit 4 - Clear INIFG in MIS0 register."]
    #[inline(always)]
    #[must_use]
    pub fn inifg(&mut self) -> InifgW<Iclr0Spec> {
        InifgW::new(self, 4)
    }
    #[doc = "Bit 5 - Clear interrupt flag for DMADONE."]
    #[inline(always)]
    #[must_use]
    pub fn dmadone(&mut self) -> DmadoneW<Iclr0Spec> {
        DmadoneW::new(self, 5)
    }
    #[doc = "Bit 6 - Clear interrupt flag for MEMRESx underflow."]
    #[inline(always)]
    #[must_use]
    pub fn uvifg(&mut self) -> UvifgW<Iclr0Spec> {
        UvifgW::new(self, 6)
    }
    #[doc = "Bit 7 - Clear ASC done flag in RIS."]
    #[inline(always)]
    #[must_use]
    pub fn ascdone(&mut self) -> AscdoneW<Iclr0Spec> {
        AscdoneW::new(self, 7)
    }
    #[doc = "Bit 8 - Clear interrupt status for MEMRES0."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg0(&mut self) -> Memresifg0W<Iclr0Spec> {
        Memresifg0W::new(self, 8)
    }
    #[doc = "Bit 9 - Clear interrupt status for MEMRES1."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg1(&mut self) -> Memresifg1W<Iclr0Spec> {
        Memresifg1W::new(self, 9)
    }
    #[doc = "Bit 10 - Clear interrupt status for MEMRES2."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg2(&mut self) -> Memresifg2W<Iclr0Spec> {
        Memresifg2W::new(self, 10)
    }
    #[doc = "Bit 11 - Clear interrupt status for MEMRES3."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg3(&mut self) -> Memresifg3W<Iclr0Spec> {
        Memresifg3W::new(self, 11)
    }
}
#[doc = "Interrupt clear register. This register allows software to clear interrupts. Writing a 1 to a bit in this register will clear the event and the corresponding RIS bit also gets cleared. If the corresponding IMASK bit is set, then the corresponding MIS register bit also gets cleared.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iclr0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
