#[doc = "Register `SYSTDMATRIG` writer"]
pub type W = crate::W<SystdmatrigSpec>;
#[doc = "Trigger a capture event on systimer event 0 from the radio\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Syst0 {
    #[doc = "1: Capture event triggered"]
    Trig = 1,
    #[doc = "0: Not capture event triggered"]
    Notrig = 0,
}
impl From<Syst0> for bool {
    #[inline(always)]
    fn from(variant: Syst0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYST0` writer - Trigger a capture event on systimer event 0 from the radio"]
pub type Syst0W<'a, REG> = crate::BitWriter<'a, REG, Syst0>;
impl<'a, REG> Syst0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Capture event triggered"]
    #[inline(always)]
    pub fn trig(self) -> &'a mut crate::W<REG> {
        self.variant(Syst0::Trig)
    }
    #[doc = "Not capture event triggered"]
    #[inline(always)]
    pub fn notrig(self) -> &'a mut crate::W<REG> {
        self.variant(Syst0::Notrig)
    }
}
#[doc = "Trigger a capture event on systimer event 0 from the radio\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Syst1 {
    #[doc = "1: Capture event triggered"]
    Trig = 1,
    #[doc = "0: Not capture event triggered"]
    Notrig = 0,
}
impl From<Syst1> for bool {
    #[inline(always)]
    fn from(variant: Syst1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYST1` writer - Trigger a capture event on systimer event 0 from the radio"]
pub type Syst1W<'a, REG> = crate::BitWriter<'a, REG, Syst1>;
impl<'a, REG> Syst1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Capture event triggered"]
    #[inline(always)]
    pub fn trig(self) -> &'a mut crate::W<REG> {
        self.variant(Syst1::Trig)
    }
    #[doc = "Not capture event triggered"]
    #[inline(always)]
    pub fn notrig(self) -> &'a mut crate::W<REG> {
        self.variant(Syst1::Notrig)
    }
}
#[doc = "Trigger a capture event on systimer event 0 from the radio\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Syst2 {
    #[doc = "1: Capture event triggered"]
    Trig = 1,
    #[doc = "0: Not capture event triggered"]
    Notrig = 0,
}
impl From<Syst2> for bool {
    #[inline(always)]
    fn from(variant: Syst2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYST2` writer - Trigger a capture event on systimer event 0 from the radio"]
pub type Syst2W<'a, REG> = crate::BitWriter<'a, REG, Syst2>;
impl<'a, REG> Syst2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Capture event triggered"]
    #[inline(always)]
    pub fn trig(self) -> &'a mut crate::W<REG> {
        self.variant(Syst2::Trig)
    }
    #[doc = "Not capture event triggered"]
    #[inline(always)]
    pub fn notrig(self) -> &'a mut crate::W<REG> {
        self.variant(Syst2::Notrig)
    }
}
#[doc = "Trigger a DMA request from the Radio\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dma {
    #[doc = "1: DMA request manually triggered"]
    Trig = 1,
    #[doc = "0: DMA not manually triggered"]
    Notrig = 0,
}
impl From<Dma> for bool {
    #[inline(always)]
    fn from(variant: Dma) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA` writer - Trigger a DMA request from the Radio"]
pub type DmaW<'a, REG> = crate::BitWriter<'a, REG, Dma>;
impl<'a, REG> DmaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "DMA request manually triggered"]
    #[inline(always)]
    pub fn trig(self) -> &'a mut crate::W<REG> {
        self.variant(Dma::Trig)
    }
    #[doc = "DMA not manually triggered"]
    #[inline(always)]
    pub fn notrig(self) -> &'a mut crate::W<REG> {
        self.variant(Dma::Notrig)
    }
}
impl W {
    #[doc = "Bit 0 - Trigger a capture event on systimer event 0 from the radio"]
    #[inline(always)]
    #[must_use]
    pub fn syst0(&mut self) -> Syst0W<SystdmatrigSpec> {
        Syst0W::new(self, 0)
    }
    #[doc = "Bit 1 - Trigger a capture event on systimer event 0 from the radio"]
    #[inline(always)]
    #[must_use]
    pub fn syst1(&mut self) -> Syst1W<SystdmatrigSpec> {
        Syst1W::new(self, 1)
    }
    #[doc = "Bit 2 - Trigger a capture event on systimer event 0 from the radio"]
    #[inline(always)]
    #[must_use]
    pub fn syst2(&mut self) -> Syst2W<SystdmatrigSpec> {
        Syst2W::new(self, 2)
    }
    #[doc = "Bit 3 - Trigger a DMA request from the Radio"]
    #[inline(always)]
    #[must_use]
    pub fn dma(&mut self) -> DmaW<SystdmatrigSpec> {
        DmaW::new(self, 3)
    }
}
#[doc = "System DMA Trigger. Manual triggering of systimer capture event or DMA trigger This comes on top of any HW driven sources configured in SYSTIMOEV\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`systdmatrig::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystdmatrigSpec;
impl crate::RegisterSpec for SystdmatrigSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`systdmatrig::W`](W) writer structure"]
impl crate::Writable for SystdmatrigSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SYSTDMATRIG to value 0"]
impl crate::Resettable for SystdmatrigSpec {
    const RESET_VALUE: u32 = 0;
}
