#[doc = "Register `CTL` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `CTL` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Configuration of the measurement block that interfaces with the analog domain.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeasEn {
    #[doc = "1: Measurements enabled (battery voltage and temperature)"]
    En = 1,
    #[doc = "0: Measurements disabled"]
    Dis = 0,
}
impl From<MeasEn> for bool {
    #[inline(always)]
    fn from(variant: MeasEn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEAS_EN` reader - Configuration of the measurement block that interfaces with the analog domain."]
pub type MeasEnR = crate::BitReader<MeasEn>;
impl MeasEnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MeasEn {
        match self.bits {
            true => MeasEn::En,
            false => MeasEn::Dis,
        }
    }
    #[doc = "Measurements enabled (battery voltage and temperature)"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == MeasEn::En
    }
    #[doc = "Measurements disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == MeasEn::Dis
    }
}
#[doc = "Field `MEAS_EN` writer - Configuration of the measurement block that interfaces with the analog domain."]
pub type MeasEnW<'a, REG> = crate::BitWriter<'a, REG, MeasEn>;
impl<'a, REG> MeasEnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Measurements enabled (battery voltage and temperature)"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(MeasEn::En)
    }
    #[doc = "Measurements disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(MeasEn::Dis)
    }
}
#[doc = "Configuration of the calculation block that converts the digital battery/temperature level to a Volt/Celsius value.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalcEn {
    #[doc = "1: Calculation enabled"]
    En = 1,
    #[doc = "0: Calculation disabled"]
    Dis = 0,
}
impl From<CalcEn> for bool {
    #[inline(always)]
    fn from(variant: CalcEn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CALC_EN` reader - Configuration of the calculation block that converts the digital battery/temperature level to a Volt/Celsius value."]
pub type CalcEnR = crate::BitReader<CalcEn>;
impl CalcEnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CalcEn {
        match self.bits {
            true => CalcEn::En,
            false => CalcEn::Dis,
        }
    }
    #[doc = "Calculation enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == CalcEn::En
    }
    #[doc = "Calculation disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == CalcEn::Dis
    }
}
#[doc = "Field `CALC_EN` writer - Configuration of the calculation block that converts the digital battery/temperature level to a Volt/Celsius value."]
pub type CalcEnW<'a, REG> = crate::BitWriter<'a, REG, CalcEn>;
impl<'a, REG> CalcEnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Calculation enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(CalcEn::En)
    }
    #[doc = "Calculation disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(CalcEn::Dis)
    }
}
#[doc = "Enables hysteresis on both battery and temperature measurements.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HystEn {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<HystEn> for bool {
    #[inline(always)]
    fn from(variant: HystEn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HYST_EN` reader - Enables hysteresis on both battery and temperature measurements."]
pub type HystEnR = crate::BitReader<HystEn>;
impl HystEnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> HystEn {
        match self.bits {
            true => HystEn::En,
            false => HystEn::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == HystEn::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == HystEn::Dis
    }
}
#[doc = "Field `HYST_EN` writer - Enables hysteresis on both battery and temperature measurements."]
pub type HystEnW<'a, REG> = crate::BitWriter<'a, REG, HystEn>;
impl<'a, REG> HystEnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(HystEn::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(HystEn::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Configuration of the measurement block that interfaces with the analog domain."]
    #[inline(always)]
    pub fn meas_en(&self) -> MeasEnR {
        MeasEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configuration of the calculation block that converts the digital battery/temperature level to a Volt/Celsius value."]
    #[inline(always)]
    pub fn calc_en(&self) -> CalcEnR {
        CalcEnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Enables hysteresis on both battery and temperature measurements."]
    #[inline(always)]
    pub fn hyst_en(&self) -> HystEnR {
        HystEnR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Configuration of the measurement block that interfaces with the analog domain."]
    #[inline(always)]
    #[must_use]
    pub fn meas_en(&mut self) -> MeasEnW<CtlSpec> {
        MeasEnW::new(self, 0)
    }
    #[doc = "Bit 1 - Configuration of the calculation block that converts the digital battery/temperature level to a Volt/Celsius value."]
    #[inline(always)]
    #[must_use]
    pub fn calc_en(&mut self) -> CalcEnW<CtlSpec> {
        CalcEnW::new(self, 1)
    }
    #[doc = "Bit 2 - Enables hysteresis on both battery and temperature measurements."]
    #[inline(always)]
    #[must_use]
    pub fn hyst_en(&mut self) -> HystEnW<CtlSpec> {
        HystEnW::new(self, 2)
    }
}
#[doc = "Control General Configuration of BATMON\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CTL to value 0x04"]
impl crate::Resettable for CtlSpec {
    const RESET_VALUE: u32 = 0x04;
}
