#[doc = "Register `IRQSET` writer"]
pub type W = crate::W<IrqsetSpec>;
#[doc = "This field sets the interrupt IRQFLAGS.PTRERR(unless a auto clear criteria was given at the same time, in which the set will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ptrerr {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Ptrerr> for bool {
    #[inline(always)]
    fn from(variant: Ptrerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PTRERR` writer - This field sets the interrupt IRQFLAGS.PTRERR(unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
pub type PtrerrW<'a, REG> = crate::BitWriter<'a, REG, Ptrerr>;
impl<'a, REG> PtrerrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Ptrerr::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Ptrerr::Noeff)
    }
}
#[doc = "This field sets the interrupt IRQFLAGS.WCLKERR(unless a auto clear criteria was given at the same time, in which the set will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wclkerr {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Wclkerr> for bool {
    #[inline(always)]
    fn from(variant: Wclkerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WCLKERR` writer - This field sets the interrupt IRQFLAGS.WCLKERR(unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
pub type WclkerrW<'a, REG> = crate::BitWriter<'a, REG, Wclkerr>;
impl<'a, REG> WclkerrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Wclkerr::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Wclkerr::Noeff)
    }
}
#[doc = "1: Sets the interrupt of IRQFLAGS.BUSERR(unless a auto clear criteria was given at the same time, in which the set will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buserr {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Buserr> for bool {
    #[inline(always)]
    fn from(variant: Buserr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSERR` writer - 1: Sets the interrupt of IRQFLAGS.BUSERR(unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
pub type BuserrW<'a, REG> = crate::BitWriter<'a, REG, Buserr>;
impl<'a, REG> BuserrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Buserr::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Buserr::Noeff)
    }
}
#[doc = "This field sets the interrupt IRQFLAGS.WCLKTIMEOUT(unless a auto clear criteria was given at the same time, in which the set will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wclktimeout {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Wclktimeout> for bool {
    #[inline(always)]
    fn from(variant: Wclktimeout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WCLKTIMEOUT` writer - This field sets the interrupt IRQFLAGS.WCLKTIMEOUT(unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
pub type WclktimeoutW<'a, REG> = crate::BitWriter<'a, REG, Wclktimeout>;
impl<'a, REG> WclktimeoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Wclktimeout::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Wclktimeout::Noeff)
    }
}
#[doc = "This field sets the interrupt IRQFLAGS.DMAOUT (unless a auto clear criteria was given at the same time, in which the set will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmaout {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dmaout> for bool {
    #[inline(always)]
    fn from(variant: Dmaout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMAOUT` writer - This field sets the interrupt IRQFLAGS.DMAOUT (unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
pub type DmaoutW<'a, REG> = crate::BitWriter<'a, REG, Dmaout>;
impl<'a, REG> DmaoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dmaout::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dmaout::Noeff)
    }
}
#[doc = "This field sets the interrupt IRQFLAGS.DMAIN (unless a auto clear criteria was given at the same time, in which the set will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmain {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dmain> for bool {
    #[inline(always)]
    fn from(variant: Dmain) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMAIN` writer - This field sets the interrupt IRQFLAGS.DMAIN (unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
pub type DmainW<'a, REG> = crate::BitWriter<'a, REG, Dmain>;
impl<'a, REG> DmainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dmain::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dmain::Noeff)
    }
}
#[doc = "This field sets the interrupt IRQFLAGS.XCNTCAPT (unless a auto clear criteria was given at the same time, in which the set will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Xcntcapt {
    #[doc = "1: Set interrupt"]
    Set = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Xcntcapt> for bool {
    #[inline(always)]
    fn from(variant: Xcntcapt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `XCNTCAPT` writer - This field sets the interrupt IRQFLAGS.XCNTCAPT (unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
pub type XcntcaptW<'a, REG> = crate::BitWriter<'a, REG, Xcntcapt>;
impl<'a, REG> XcntcaptW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set interrupt"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Xcntcapt::Set)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Xcntcapt::Noeff)
    }
}
impl W {
    #[doc = "Bit 0 - This field sets the interrupt IRQFLAGS.PTRERR(unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn ptrerr(&mut self) -> PtrerrW<IrqsetSpec> {
        PtrerrW::new(self, 0)
    }
    #[doc = "Bit 1 - This field sets the interrupt IRQFLAGS.WCLKERR(unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn wclkerr(&mut self) -> WclkerrW<IrqsetSpec> {
        WclkerrW::new(self, 1)
    }
    #[doc = "Bit 2 - 1: Sets the interrupt of IRQFLAGS.BUSERR(unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn buserr(&mut self) -> BuserrW<IrqsetSpec> {
        BuserrW::new(self, 2)
    }
    #[doc = "Bit 3 - This field sets the interrupt IRQFLAGS.WCLKTIMEOUT(unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn wclktimeout(&mut self) -> WclktimeoutW<IrqsetSpec> {
        WclktimeoutW::new(self, 3)
    }
    #[doc = "Bit 4 - This field sets the interrupt IRQFLAGS.DMAOUT (unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn dmaout(&mut self) -> DmaoutW<IrqsetSpec> {
        DmaoutW::new(self, 4)
    }
    #[doc = "Bit 5 - This field sets the interrupt IRQFLAGS.DMAIN (unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn dmain(&mut self) -> DmainW<IrqsetSpec> {
        DmainW::new(self, 5)
    }
    #[doc = "Bit 6 - This field sets the interrupt IRQFLAGS.XCNTCAPT (unless a auto clear criteria was given at the same time, in which the set will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn xcntcapt(&mut self) -> XcntcaptW<IrqsetSpec> {
        XcntcaptW::new(self, 6)
    }
}
#[doc = "Interrupt Set Register. This register can be used by software for diagnostics and safety checking purposes.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`irqset::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrqsetSpec;
impl crate::RegisterSpec for IrqsetSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`irqset::W`](W) writer structure"]
impl crate::Writable for IrqsetSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IRQSET to value 0"]
impl crate::Resettable for IrqsetSpec {
    const RESET_VALUE: u32 = 0;
}
