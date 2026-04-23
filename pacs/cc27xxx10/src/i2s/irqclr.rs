#[doc = "Register `IRQCLR` writer"]
pub type W = crate::W<IrqclrSpec>;
#[doc = "This field clears the interrupt IRQFLAGS.PTRERR (unless a set criteria was given at the same time in which the clear will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ptrerr {
    #[doc = "1: Clear interrupt"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Ptrerr> for bool {
    #[inline(always)]
    fn from(variant: Ptrerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PTRERR` writer - This field clears the interrupt IRQFLAGS.PTRERR (unless a set criteria was given at the same time in which the clear will be ignored)"]
pub type PtrerrW<'a, REG> = crate::BitWriter<'a, REG, Ptrerr>;
impl<'a, REG> PtrerrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Ptrerr::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Ptrerr::Noeff)
    }
}
#[doc = "This field clears the interrupt IRQFLAGS.WCLKERR (unless a set criteria was given at the same time in which the clear will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wclkerr {
    #[doc = "1: Clear interrupt"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Wclkerr> for bool {
    #[inline(always)]
    fn from(variant: Wclkerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WCLKERR` writer - This field clears the interrupt IRQFLAGS.WCLKERR (unless a set criteria was given at the same time in which the clear will be ignored)"]
pub type WclkerrW<'a, REG> = crate::BitWriter<'a, REG, Wclkerr>;
impl<'a, REG> WclkerrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Wclkerr::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Wclkerr::Noeff)
    }
}
#[doc = "This field clears the interrupt IRQFLAGS.BUSERR (unless a set criteria was given at the same time in which the clear will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buserr {
    #[doc = "1: Clear interrupt"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Buserr> for bool {
    #[inline(always)]
    fn from(variant: Buserr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSERR` writer - This field clears the interrupt IRQFLAGS.BUSERR (unless a set criteria was given at the same time in which the clear will be ignored)"]
pub type BuserrW<'a, REG> = crate::BitWriter<'a, REG, Buserr>;
impl<'a, REG> BuserrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Buserr::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Buserr::Noeff)
    }
}
#[doc = "1: Clears the interrupt of IRQFLAGS.WCLKTIMEOUT (unless a set criteria was given at the same time in which the clear will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wclktimeout {
    #[doc = "1: Clear interrupt"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Wclktimeout> for bool {
    #[inline(always)]
    fn from(variant: Wclktimeout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WCLKTIMEOUT` writer - 1: Clears the interrupt of IRQFLAGS.WCLKTIMEOUT (unless a set criteria was given at the same time in which the clear will be ignored)"]
pub type WclktimeoutW<'a, REG> = crate::BitWriter<'a, REG, Wclktimeout>;
impl<'a, REG> WclktimeoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Wclktimeout::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Wclktimeout::Noeff)
    }
}
#[doc = "This field clears the interrupt IRQFLAGS.DMAOUT (unless a set criteria was given at the same time in which the clear will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmaout {
    #[doc = "1: Clear interrupt"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dmaout> for bool {
    #[inline(always)]
    fn from(variant: Dmaout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMAOUT` writer - This field clears the interrupt IRQFLAGS.DMAOUT (unless a set criteria was given at the same time in which the clear will be ignored)"]
pub type DmaoutW<'a, REG> = crate::BitWriter<'a, REG, Dmaout>;
impl<'a, REG> DmaoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dmaout::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dmaout::Noeff)
    }
}
#[doc = "This field clears the interrupt of IRQFLAGS.DMAIN (unless a set criteria was given at the same time in which the clear will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmain {
    #[doc = "1: Clear interrupt"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Dmain> for bool {
    #[inline(always)]
    fn from(variant: Dmain) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMAIN` writer - This field clears the interrupt of IRQFLAGS.DMAIN (unless a set criteria was given at the same time in which the clear will be ignored)"]
pub type DmainW<'a, REG> = crate::BitWriter<'a, REG, Dmain>;
impl<'a, REG> DmainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Dmain::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Dmain::Noeff)
    }
}
#[doc = "Ths field clears the interrupt IRQFLAGS.XCNTCAPT (unless a set criteria was given at the same time in which the clear will be ignored)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Xcntcapt {
    #[doc = "1: Clear interrupt"]
    Clr = 1,
    #[doc = "0: Writing 0 has no effect"]
    Noeff = 0,
}
impl From<Xcntcapt> for bool {
    #[inline(always)]
    fn from(variant: Xcntcapt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `XCNTCAPT` writer - Ths field clears the interrupt IRQFLAGS.XCNTCAPT (unless a set criteria was given at the same time in which the clear will be ignored)"]
pub type XcntcaptW<'a, REG> = crate::BitWriter<'a, REG, Xcntcapt>;
impl<'a, REG> XcntcaptW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear interrupt"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Xcntcapt::Clr)
    }
    #[doc = "Writing 0 has no effect"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Xcntcapt::Noeff)
    }
}
impl W {
    #[doc = "Bit 0 - This field clears the interrupt IRQFLAGS.PTRERR (unless a set criteria was given at the same time in which the clear will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn ptrerr(&mut self) -> PtrerrW<IrqclrSpec> {
        PtrerrW::new(self, 0)
    }
    #[doc = "Bit 1 - This field clears the interrupt IRQFLAGS.WCLKERR (unless a set criteria was given at the same time in which the clear will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn wclkerr(&mut self) -> WclkerrW<IrqclrSpec> {
        WclkerrW::new(self, 1)
    }
    #[doc = "Bit 2 - This field clears the interrupt IRQFLAGS.BUSERR (unless a set criteria was given at the same time in which the clear will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn buserr(&mut self) -> BuserrW<IrqclrSpec> {
        BuserrW::new(self, 2)
    }
    #[doc = "Bit 3 - 1: Clears the interrupt of IRQFLAGS.WCLKTIMEOUT (unless a set criteria was given at the same time in which the clear will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn wclktimeout(&mut self) -> WclktimeoutW<IrqclrSpec> {
        WclktimeoutW::new(self, 3)
    }
    #[doc = "Bit 4 - This field clears the interrupt IRQFLAGS.DMAOUT (unless a set criteria was given at the same time in which the clear will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn dmaout(&mut self) -> DmaoutW<IrqclrSpec> {
        DmaoutW::new(self, 4)
    }
    #[doc = "Bit 5 - This field clears the interrupt of IRQFLAGS.DMAIN (unless a set criteria was given at the same time in which the clear will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn dmain(&mut self) -> DmainW<IrqclrSpec> {
        DmainW::new(self, 5)
    }
    #[doc = "Bit 6 - Ths field clears the interrupt IRQFLAGS.XCNTCAPT (unless a set criteria was given at the same time in which the clear will be ignored)"]
    #[inline(always)]
    #[must_use]
    pub fn xcntcapt(&mut self) -> XcntcaptW<IrqclrSpec> {
        XcntcaptW::new(self, 6)
    }
}
#[doc = "Interrupt clear register. This register allows software to clear interrupts.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`irqclr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrqclrSpec;
impl crate::RegisterSpec for IrqclrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`irqclr::W`](W) writer structure"]
impl crate::Writable for IrqclrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IRQCLR to value 0"]
impl crate::Resettable for IrqclrSpec {
    const RESET_VALUE: u32 = 0;
}
