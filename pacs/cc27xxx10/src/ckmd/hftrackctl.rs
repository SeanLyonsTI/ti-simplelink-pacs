#[doc = "Register `HFTRACKCTL` reader"]
pub type R = crate::R<HftrackctlSpec>;
#[doc = "Register `HFTRACKCTL` writer"]
pub type W = crate::W<HftrackctlSpec>;
#[doc = "Field `RATIO` reader - Reference clock ratio. Ratio format is 2b.24b RATIO = 24MHz / (2*reference-frequency) * 2^24 Commonly used reference clock frequencies are provided as enumerations."]
pub type RatioR = crate::FieldReader<u32>;
#[doc = "Field `RATIO` writer - Reference clock ratio. Ratio format is 2b.24b RATIO = 24MHz / (2*reference-frequency) * 2^24 Commonly used reference clock frequencies are provided as enumerations."]
pub type RatioW<'a, REG> = crate::FieldWriter<'a, REG, 26, u32>;
#[doc = "Select the reference clock for the tracking loop. Change only while the tracking loop is disabled.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Refclk {
    #[doc = "2: Select GPI as reference clock."]
    Gpi = 2,
    #[doc = "1: Select LRF reference clock."]
    Lrf = 1,
    #[doc = "0: Select HFXT as reference clock."]
    Hfxt = 0,
}
impl From<Refclk> for u8 {
    #[inline(always)]
    fn from(variant: Refclk) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Refclk {
    type Ux = u8;
}
impl crate::IsEnum for Refclk {}
#[doc = "Field `REFCLK` reader - Select the reference clock for the tracking loop. Change only while the tracking loop is disabled."]
pub type RefclkR = crate::FieldReader<Refclk>;
impl RefclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Refclk> {
        match self.bits {
            2 => Some(Refclk::Gpi),
            1 => Some(Refclk::Lrf),
            0 => Some(Refclk::Hfxt),
            _ => None,
        }
    }
    #[doc = "Select GPI as reference clock."]
    #[inline(always)]
    pub fn is_gpi(&self) -> bool {
        *self == Refclk::Gpi
    }
    #[doc = "Select LRF reference clock."]
    #[inline(always)]
    pub fn is_lrf(&self) -> bool {
        *self == Refclk::Lrf
    }
    #[doc = "Select HFXT as reference clock."]
    #[inline(always)]
    pub fn is_hfxt(&self) -> bool {
        *self == Refclk::Hfxt
    }
}
#[doc = "Field `REFCLK` writer - Select the reference clock for the tracking loop. Change only while the tracking loop is disabled."]
pub type RefclkW<'a, REG> = crate::FieldWriter<'a, REG, 2, Refclk>;
impl<'a, REG> RefclkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Select GPI as reference clock."]
    #[inline(always)]
    pub fn gpi(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Gpi)
    }
    #[doc = "Select LRF reference clock."]
    #[inline(always)]
    pub fn lrf(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Lrf)
    }
    #[doc = "Select HFXT as reference clock."]
    #[inline(always)]
    pub fn hfxt(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Hfxt)
    }
}
#[doc = "When the HFOSC tracking loop is not running, this bitfield can be used to set the condition to automatically lower the HFOSC frequency. This will prevent frequency drift that may lead to SOC instability.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Underclk {
    #[doc = "3: Temperature event from Batmon or Timer event"]
    Both = 3,
    #[doc = "2: Temperature event from Batmon"]
    Batmon = 2,
    #[doc = "1: Timer event"]
    Timer = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Underclk> for u8 {
    #[inline(always)]
    fn from(variant: Underclk) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Underclk {
    type Ux = u8;
}
impl crate::IsEnum for Underclk {}
#[doc = "Field `UNDERCLK` reader - When the HFOSC tracking loop is not running, this bitfield can be used to set the condition to automatically lower the HFOSC frequency. This will prevent frequency drift that may lead to SOC instability."]
pub type UnderclkR = crate::FieldReader<Underclk>;
impl UnderclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Underclk {
        match self.bits {
            3 => Underclk::Both,
            2 => Underclk::Batmon,
            1 => Underclk::Timer,
            0 => Underclk::Dis,
            _ => unreachable!(),
        }
    }
    #[doc = "Temperature event from Batmon or Timer event"]
    #[inline(always)]
    pub fn is_both(&self) -> bool {
        *self == Underclk::Both
    }
    #[doc = "Temperature event from Batmon"]
    #[inline(always)]
    pub fn is_batmon(&self) -> bool {
        *self == Underclk::Batmon
    }
    #[doc = "Timer event"]
    #[inline(always)]
    pub fn is_timer(&self) -> bool {
        *self == Underclk::Timer
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Underclk::Dis
    }
}
#[doc = "Field `UNDERCLK` writer - When the HFOSC tracking loop is not running, this bitfield can be used to set the condition to automatically lower the HFOSC frequency. This will prevent frequency drift that may lead to SOC instability."]
pub type UnderclkW<'a, REG> = crate::FieldWriter<'a, REG, 2, Underclk, crate::Safe>;
impl<'a, REG> UnderclkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Temperature event from Batmon or Timer event"]
    #[inline(always)]
    pub fn both(self) -> &'a mut crate::W<REG> {
        self.variant(Underclk::Both)
    }
    #[doc = "Temperature event from Batmon"]
    #[inline(always)]
    pub fn batmon(self) -> &'a mut crate::W<REG> {
        self.variant(Underclk::Batmon)
    }
    #[doc = "Timer event"]
    #[inline(always)]
    pub fn timer(self) -> &'a mut crate::W<REG> {
        self.variant(Underclk::Timer)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Underclk::Dis)
    }
}
#[doc = "Field `DSMBYP` reader - Bypass Delta-Sigma-Modulation of fine trim."]
pub type DsmbypR = crate::BitReader;
#[doc = "Field `DSMBYP` writer - Bypass Delta-Sigma-Modulation of fine trim."]
pub type DsmbypW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EN` reader - Enable tracking loop."]
pub type EnR = crate::BitReader;
#[doc = "Field `EN` writer - Enable tracking loop."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:25 - Reference clock ratio. Ratio format is 2b.24b RATIO = 24MHz / (2*reference-frequency) * 2^24 Commonly used reference clock frequencies are provided as enumerations."]
    #[inline(always)]
    pub fn ratio(&self) -> RatioR {
        RatioR::new(self.bits & 0x03ff_ffff)
    }
    #[doc = "Bits 26:27 - Select the reference clock for the tracking loop. Change only while the tracking loop is disabled."]
    #[inline(always)]
    pub fn refclk(&self) -> RefclkR {
        RefclkR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - When the HFOSC tracking loop is not running, this bitfield can be used to set the condition to automatically lower the HFOSC frequency. This will prevent frequency drift that may lead to SOC instability."]
    #[inline(always)]
    pub fn underclk(&self) -> UnderclkR {
        UnderclkR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bit 30 - Bypass Delta-Sigma-Modulation of fine trim."]
    #[inline(always)]
    pub fn dsmbyp(&self) -> DsmbypR {
        DsmbypR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Enable tracking loop."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:25 - Reference clock ratio. Ratio format is 2b.24b RATIO = 24MHz / (2*reference-frequency) * 2^24 Commonly used reference clock frequencies are provided as enumerations."]
    #[inline(always)]
    #[must_use]
    pub fn ratio(&mut self) -> RatioW<HftrackctlSpec> {
        RatioW::new(self, 0)
    }
    #[doc = "Bits 26:27 - Select the reference clock for the tracking loop. Change only while the tracking loop is disabled."]
    #[inline(always)]
    #[must_use]
    pub fn refclk(&mut self) -> RefclkW<HftrackctlSpec> {
        RefclkW::new(self, 26)
    }
    #[doc = "Bits 28:29 - When the HFOSC tracking loop is not running, this bitfield can be used to set the condition to automatically lower the HFOSC frequency. This will prevent frequency drift that may lead to SOC instability."]
    #[inline(always)]
    #[must_use]
    pub fn underclk(&mut self) -> UnderclkW<HftrackctlSpec> {
        UnderclkW::new(self, 28)
    }
    #[doc = "Bit 30 - Bypass Delta-Sigma-Modulation of fine trim."]
    #[inline(always)]
    #[must_use]
    pub fn dsmbyp(&mut self) -> DsmbypW<HftrackctlSpec> {
        DsmbypW::new(self, 30)
    }
    #[doc = "Bit 31 - Enable tracking loop."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<HftrackctlSpec> {
        EnW::new(self, 31)
    }
}
#[doc = "High frequency tracking loop control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hftrackctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hftrackctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HftrackctlSpec;
impl crate::RegisterSpec for HftrackctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hftrackctl::R`](R) reader structure"]
impl crate::Readable for HftrackctlSpec {}
#[doc = "`write(|w| ..)` method takes [`hftrackctl::W`](W) writer structure"]
impl crate::Writable for HftrackctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets HFTRACKCTL to value 0x0040_0000"]
impl crate::Resettable for HftrackctlSpec {
    const RESET_VALUE: u32 = 0x0040_0000;
}
