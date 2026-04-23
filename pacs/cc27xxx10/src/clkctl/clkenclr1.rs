#[doc = "Register `CLKENCLR1` writer"]
pub type W = crate::W<Clkenclr1Spec>;
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hsm {
    #[doc = "1: Clear IP clock enable"]
    ClkClr = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Hsm> for bool {
    #[inline(always)]
    fn from(variant: Hsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HSM` writer - Configure IP clock enable"]
pub type HsmW<'a, REG> = crate::BitWriter<'a, REG, Hsm>;
impl<'a, REG> HsmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear IP clock enable"]
    #[inline(always)]
    pub fn clk_clr(self) -> &'a mut crate::W<REG> {
        self.variant(Hsm::ClkClr)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Hsm::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apu {
    #[doc = "1: Clear IP clock enable"]
    ClkClr = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Apu> for bool {
    #[inline(always)]
    fn from(variant: Apu) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `APU` writer - Configure IP clock enable"]
pub type ApuW<'a, REG> = crate::BitWriter<'a, REG, Apu>;
impl<'a, REG> ApuW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear IP clock enable"]
    #[inline(always)]
    pub fn clk_clr(self) -> &'a mut crate::W<REG> {
        self.variant(Apu::ClkClr)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Apu::ClkUnchgd)
    }
}
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mcan {
    #[doc = "1: Clear IP clock enable"]
    ClkClr = 1,
    #[doc = "0: IP clock enable is unchanged"]
    ClkUnchgd = 0,
}
impl From<Mcan> for bool {
    #[inline(always)]
    fn from(variant: Mcan) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MCAN` writer - Configure IP clock enable"]
pub type McanW<'a, REG> = crate::BitWriter<'a, REG, Mcan>;
impl<'a, REG> McanW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear IP clock enable"]
    #[inline(always)]
    pub fn clk_clr(self) -> &'a mut crate::W<REG> {
        self.variant(Mcan::ClkClr)
    }
    #[doc = "IP clock enable is unchanged"]
    #[inline(always)]
    pub fn clk_unchgd(self) -> &'a mut crate::W<REG> {
        self.variant(Mcan::ClkUnchgd)
    }
}
impl W {
    #[doc = "Bit 4 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn hsm(&mut self) -> HsmW<Clkenclr1Spec> {
        HsmW::new(self, 4)
    }
    #[doc = "Bit 5 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn apu(&mut self) -> ApuW<Clkenclr1Spec> {
        ApuW::new(self, 5)
    }
    #[doc = "Bit 6 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn mcan(&mut self) -> McanW<Clkenclr1Spec> {
        McanW::new(self, 6)
    }
}
#[doc = "Clock Enable Clear Register 1. This register disables IP clocks in the system. Used to clear the corresponding fields in CLKCFG1 to 0.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`clkenclr1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Clkenclr1Spec;
impl crate::RegisterSpec for Clkenclr1Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`clkenclr1::W`](W) writer structure"]
impl crate::Writable for Clkenclr1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CLKENCLR1 to value 0"]
impl crate::Resettable for Clkenclr1Spec {
    const RESET_VALUE: u32 = 0;
}
