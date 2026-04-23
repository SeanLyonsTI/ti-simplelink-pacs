#[doc = "Register `CLKENSET1` writer"]
pub type W = crate::W<Clkenset1Spec>;
#[doc = "Configure IP clock enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hsm {
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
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
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Hsm::ClkSet)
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
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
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
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Apu::ClkSet)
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
    #[doc = "1: Set IP clock enable"]
    ClkSet = 1,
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
    #[doc = "Set IP clock enable"]
    #[inline(always)]
    pub fn clk_set(self) -> &'a mut crate::W<REG> {
        self.variant(Mcan::ClkSet)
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
    pub fn hsm(&mut self) -> HsmW<Clkenset1Spec> {
        HsmW::new(self, 4)
    }
    #[doc = "Bit 5 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn apu(&mut self) -> ApuW<Clkenset1Spec> {
        ApuW::new(self, 5)
    }
    #[doc = "Bit 6 - Configure IP clock enable"]
    #[inline(always)]
    #[must_use]
    pub fn mcan(&mut self) -> McanW<Clkenset1Spec> {
        McanW::new(self, 6)
    }
}
#[doc = "Clock Enable Set Register 1. This register enables IP clocks in the system. Used to set the corresponding fields in CLKCFG1 to 1.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`clkenset1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Clkenset1Spec;
impl crate::RegisterSpec for Clkenset1Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`clkenset1::W`](W) writer structure"]
impl crate::Writable for Clkenset1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CLKENSET1 to value 0"]
impl crate::Resettable for Clkenset1Spec {
    const RESET_VALUE: u32 = 0;
}
