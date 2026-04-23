#[doc = "Register `IDLECFG` reader"]
pub type R = crate::R<IdlecfgSpec>;
#[doc = "Register `IDLECFG` writer"]
pub type W = crate::W<IdlecfgSpec>;
#[doc = "Flash LDO configuration in SLEEP/IDLE mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    #[doc = "1: Flash LDO is off in SLEEP/IDLE mode. Decreases power consumption in SLEEP/IDLE mode, but gives longer wake up time. Note: NVM clock is turned off independent of DMA status. Therefore SW must ensure that DMA never access NVM in this mode."]
    LdoOff = 1,
    #[doc = "0: Flash LDO is on in SLEEP/IDLE mode. Gives fast wake up time from SLEEP/IDLE mode, but increased power consumption."]
    LdoOn = 0,
}
impl From<Mode> for bool {
    #[inline(always)]
    fn from(variant: Mode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MODE` reader - Flash LDO configuration in SLEEP/IDLE mode."]
pub type ModeR = crate::BitReader<Mode>;
impl ModeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mode {
        match self.bits {
            true => Mode::LdoOff,
            false => Mode::LdoOn,
        }
    }
    #[doc = "Flash LDO is off in SLEEP/IDLE mode. Decreases power consumption in SLEEP/IDLE mode, but gives longer wake up time. Note: NVM clock is turned off independent of DMA status. Therefore SW must ensure that DMA never access NVM in this mode."]
    #[inline(always)]
    pub fn is_ldo_off(&self) -> bool {
        *self == Mode::LdoOff
    }
    #[doc = "Flash LDO is on in SLEEP/IDLE mode. Gives fast wake up time from SLEEP/IDLE mode, but increased power consumption."]
    #[inline(always)]
    pub fn is_ldo_on(&self) -> bool {
        *self == Mode::LdoOn
    }
}
#[doc = "Field `MODE` writer - Flash LDO configuration in SLEEP/IDLE mode."]
pub type ModeW<'a, REG> = crate::BitWriter<'a, REG, Mode>;
impl<'a, REG> ModeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Flash LDO is off in SLEEP/IDLE mode. Decreases power consumption in SLEEP/IDLE mode, but gives longer wake up time. Note: NVM clock is turned off independent of DMA status. Therefore SW must ensure that DMA never access NVM in this mode."]
    #[inline(always)]
    pub fn ldo_off(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::LdoOff)
    }
    #[doc = "Flash LDO is on in SLEEP/IDLE mode. Gives fast wake up time from SLEEP/IDLE mode, but increased power consumption."]
    #[inline(always)]
    pub fn ldo_on(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::LdoOn)
    }
}
impl R {
    #[doc = "Bit 0 - Flash LDO configuration in SLEEP/IDLE mode."]
    #[inline(always)]
    pub fn mode(&self) -> ModeR {
        ModeR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Flash LDO configuration in SLEEP/IDLE mode."]
    #[inline(always)]
    #[must_use]
    pub fn mode(&mut self) -> ModeW<IdlecfgSpec> {
        ModeW::new(self, 0)
    }
}
#[doc = "IDLE Configuration Register. This register contains flash LDO configuration for IDLE mode.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`idlecfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`idlecfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IdlecfgSpec;
impl crate::RegisterSpec for IdlecfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`idlecfg::R`](R) reader structure"]
impl crate::Readable for IdlecfgSpec {}
#[doc = "`write(|w| ..)` method takes [`idlecfg::W`](W) writer structure"]
impl crate::Writable for IdlecfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IDLECFG to value 0"]
impl crate::Resettable for IdlecfgSpec {
    const RESET_VALUE: u32 = 0;
}
