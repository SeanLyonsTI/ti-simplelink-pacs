#[doc = "Register `HFXTCTL` reader"]
pub type R = crate::R<HfxtctlSpec>;
#[doc = "Register `HFXTCTL` writer"]
pub type W = crate::W<HfxtctlSpec>;
#[doc = "Turn on/off HFXT during STANDBY entry/exit.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Auto {
    #[doc = "1: HFXT turned off when entring STANDBY and turned on when leaving STANDBY."]
    En = 1,
    #[doc = "0: HFXT is neither turned on/off during STANDBY entry/exit"]
    Dis = 0,
}
impl From<Auto> for bool {
    #[inline(always)]
    fn from(variant: Auto) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AUTO` reader - Turn on/off HFXT during STANDBY entry/exit."]
pub type AutoR = crate::BitReader<Auto>;
impl AutoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Auto {
        match self.bits {
            true => Auto::En,
            false => Auto::Dis,
        }
    }
    #[doc = "HFXT turned off when entring STANDBY and turned on when leaving STANDBY."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Auto::En
    }
    #[doc = "HFXT is neither turned on/off during STANDBY entry/exit"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Auto::Dis
    }
}
#[doc = "Field `AUTO` writer - Turn on/off HFXT during STANDBY entry/exit."]
pub type AutoW<'a, REG> = crate::BitWriter<'a, REG, Auto>;
impl<'a, REG> AutoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "HFXT turned off when entring STANDBY and turned on when leaving STANDBY."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Auto::En)
    }
    #[doc = "HFXT is neither turned on/off during STANDBY entry/exit"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Auto::Dis)
    }
}
#[doc = "LF Calibration Enable. Turn on/off HFXT periodically to perform LF oscillator calibration. LF oscillator period and measurement time is configured through LFCAL.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lfcal {
    #[doc = "1: HFXT on/off periodically for LF calibration is enabled."]
    En = 1,
    #[doc = "0: HFXT on/off periodically for LF calibration is disabled."]
    Dis = 0,
}
impl From<Lfcal> for bool {
    #[inline(always)]
    fn from(variant: Lfcal) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LFCAL` reader - LF Calibration Enable. Turn on/off HFXT periodically to perform LF oscillator calibration. LF oscillator period and measurement time is configured through LFCAL."]
pub type LfcalR = crate::BitReader<Lfcal>;
impl LfcalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lfcal {
        match self.bits {
            true => Lfcal::En,
            false => Lfcal::Dis,
        }
    }
    #[doc = "HFXT on/off periodically for LF calibration is enabled."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lfcal::En
    }
    #[doc = "HFXT on/off periodically for LF calibration is disabled."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lfcal::Dis
    }
}
#[doc = "Field `LFCAL` writer - LF Calibration Enable. Turn on/off HFXT periodically to perform LF oscillator calibration. LF oscillator period and measurement time is configured through LFCAL."]
pub type LfcalW<'a, REG> = crate::BitWriter<'a, REG, Lfcal>;
impl<'a, REG> LfcalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "HFXT on/off periodically for LF calibration is enabled."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lfcal::En)
    }
    #[doc = "HFXT on/off periodically for LF calibration is disabled."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lfcal::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Turn on/off HFXT during STANDBY entry/exit."]
    #[inline(always)]
    pub fn auto(&self) -> AutoR {
        AutoR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - LF Calibration Enable. Turn on/off HFXT periodically to perform LF oscillator calibration. LF oscillator period and measurement time is configured through LFCAL."]
    #[inline(always)]
    pub fn lfcal(&self) -> LfcalR {
        LfcalR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Turn on/off HFXT during STANDBY entry/exit."]
    #[inline(always)]
    #[must_use]
    pub fn auto(&mut self) -> AutoW<HfxtctlSpec> {
        AutoW::new(self, 0)
    }
    #[doc = "Bit 1 - LF Calibration Enable. Turn on/off HFXT periodically to perform LF oscillator calibration. LF oscillator period and measurement time is configured through LFCAL."]
    #[inline(always)]
    #[must_use]
    pub fn lfcal(&mut self) -> LfcalW<HfxtctlSpec> {
        LfcalW::new(self, 1)
    }
}
#[doc = "HFXT Control Register. This register controls features to turn on/off HFXT automatically.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxtctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hfxtctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HfxtctlSpec;
impl crate::RegisterSpec for HfxtctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hfxtctl::R`](R) reader structure"]
impl crate::Readable for HfxtctlSpec {}
#[doc = "`write(|w| ..)` method takes [`hfxtctl::W`](W) writer structure"]
impl crate::Writable for HfxtctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets HFXTCTL to value 0x01"]
impl crate::Resettable for HfxtctlSpec {
    const RESET_VALUE: u32 = 0x01;
}
