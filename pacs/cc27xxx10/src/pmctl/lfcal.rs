#[doc = "Register `LFCAL` reader"]
pub type R = crate::R<LfcalSpec>;
#[doc = "Register `LFCAL` writer"]
pub type W = crate::W<LfcalSpec>;
#[doc = "LFCAL period time, given in number of 256 * 32kHz periods.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Per {
    #[doc = "255: Maximum LFCAL period time"]
    Max = 255,
}
impl From<Per> for u8 {
    #[inline(always)]
    fn from(variant: Per) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Per {
    type Ux = u8;
}
impl crate::IsEnum for Per {}
#[doc = "Field `PER` reader - LFCAL period time, given in number of 256 * 32kHz periods."]
pub type PerR = crate::FieldReader<Per>;
impl PerR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Per> {
        match self.bits {
            255 => Some(Per::Max),
            _ => None,
        }
    }
    #[doc = "Maximum LFCAL period time"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Per::Max
    }
}
#[doc = "Field `PER` writer - LFCAL period time, given in number of 256 * 32kHz periods."]
pub type PerW<'a, REG> = crate::FieldWriter<'a, REG, 8, Per>;
impl<'a, REG> PerW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Maximum LFCAL period time"]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Per::Max)
    }
}
#[doc = "LFCAL measurment time, given in number of 32kHz periods.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Meas {
    #[doc = "255: Maximum LFCAL measurment time"]
    Max = 255,
}
impl From<Meas> for u8 {
    #[inline(always)]
    fn from(variant: Meas) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Meas {
    type Ux = u8;
}
impl crate::IsEnum for Meas {}
#[doc = "Field `MEAS` reader - LFCAL measurment time, given in number of 32kHz periods."]
pub type MeasR = crate::FieldReader<Meas>;
impl MeasR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Meas> {
        match self.bits {
            255 => Some(Meas::Max),
            _ => None,
        }
    }
    #[doc = "Maximum LFCAL measurment time"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Meas::Max
    }
}
#[doc = "Field `MEAS` writer - LFCAL measurment time, given in number of 32kHz periods."]
pub type MeasW<'a, REG> = crate::FieldWriter<'a, REG, 8, Meas>;
impl<'a, REG> MeasW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Maximum LFCAL measurment time"]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Meas::Max)
    }
}
#[doc = "CKM qualifier configuration. Used to qualify that LF calibration is completed before HFXT is request off.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qual {
    #[doc = "1: Enable CKM qualifier"]
    En = 1,
    #[doc = "0: Disable CKM qualifier"]
    Dis = 0,
}
impl From<Qual> for bool {
    #[inline(always)]
    fn from(variant: Qual) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `QUAL` reader - CKM qualifier configuration. Used to qualify that LF calibration is completed before HFXT is request off."]
pub type QualR = crate::BitReader<Qual>;
impl QualR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Qual {
        match self.bits {
            true => Qual::En,
            false => Qual::Dis,
        }
    }
    #[doc = "Enable CKM qualifier"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Qual::En
    }
    #[doc = "Disable CKM qualifier"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Qual::Dis
    }
}
#[doc = "Field `QUAL` writer - CKM qualifier configuration. Used to qualify that LF calibration is completed before HFXT is request off."]
pub type QualW<'a, REG> = crate::BitWriter<'a, REG, Qual>;
impl<'a, REG> QualW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable CKM qualifier"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Qual::En)
    }
    #[doc = "Disable CKM qualifier"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Qual::Dis)
    }
}
impl R {
    #[doc = "Bits 0:7 - LFCAL period time, given in number of 256 * 32kHz periods."]
    #[inline(always)]
    pub fn per(&self) -> PerR {
        PerR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - LFCAL measurment time, given in number of 32kHz periods."]
    #[inline(always)]
    pub fn meas(&self) -> MeasR {
        MeasR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 31 - CKM qualifier configuration. Used to qualify that LF calibration is completed before HFXT is request off."]
    #[inline(always)]
    pub fn qual(&self) -> QualR {
        QualR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - LFCAL period time, given in number of 256 * 32kHz periods."]
    #[inline(always)]
    #[must_use]
    pub fn per(&mut self) -> PerW<LfcalSpec> {
        PerW::new(self, 0)
    }
    #[doc = "Bits 16:23 - LFCAL measurment time, given in number of 32kHz periods."]
    #[inline(always)]
    #[must_use]
    pub fn meas(&mut self) -> MeasW<LfcalSpec> {
        MeasW::new(self, 16)
    }
    #[doc = "Bit 31 - CKM qualifier configuration. Used to qualify that LF calibration is completed before HFXT is request off."]
    #[inline(always)]
    #[must_use]
    pub fn qual(&mut self) -> QualW<LfcalSpec> {
        QualW::new(self, 31)
    }
}
#[doc = "Low Frequency Calibration Register. This register contains the period and measurement time setting used for LF oscillator calibration. The LF calibartion feature is enabled through HFXTCTL.LFCAL.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfcal::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfcal::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LfcalSpec;
impl crate::RegisterSpec for LfcalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lfcal::R`](R) reader structure"]
impl crate::Readable for LfcalSpec {}
#[doc = "`write(|w| ..)` method takes [`lfcal::W`](W) writer structure"]
impl crate::Writable for LfcalSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LFCAL to value 0"]
impl crate::Resettable for LfcalSpec {
    const RESET_VALUE: u32 = 0;
}
