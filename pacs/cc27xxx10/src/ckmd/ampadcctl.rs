#[doc = "Register `AMPADCCTL` reader"]
pub type R = crate::R<AmpadcctlSpec>;
#[doc = "Register `AMPADCCTL` writer"]
pub type W = crate::W<AmpadcctlSpec>;
#[doc = "Field `SARSTRT` reader - Internal. Only to be used through TI provided API."]
pub type SarstrtR = crate::BitReader;
#[doc = "Field `SARSTRT` writer - Internal. Only to be used through TI provided API."]
pub type SarstrtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COMPSTRT` reader - Internal. Only to be used through TI provided API."]
pub type CompstrtR = crate::BitReader;
#[doc = "Field `COMPSTRT` writer - Internal. Only to be used through TI provided API."]
pub type CompstrtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Srcsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Peak = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Bias = 0,
}
impl From<Srcsel> for bool {
    #[inline(always)]
    fn from(variant: Srcsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type SrcselR = crate::BitReader<Srcsel>;
impl SrcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Srcsel {
        match self.bits {
            true => Srcsel::Peak,
            false => Srcsel::Bias,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_peak(&self) -> bool {
        *self == Srcsel::Peak
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bias(&self) -> bool {
        *self == Srcsel::Bias
    }
}
#[doc = "Field `SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type SrcselW<'a, REG> = crate::BitWriter<'a, REG, Srcsel>;
impl<'a, REG> SrcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peak(self) -> &'a mut crate::W<REG> {
        self.variant(Srcsel::Peak)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bias(self) -> &'a mut crate::W<REG> {
        self.variant(Srcsel::Bias)
    }
}
#[doc = "Field `COMPVAL` reader - Internal. Only to be used through TI provided API."]
pub type CompvalR = crate::FieldReader;
#[doc = "Field `COMPVAL` writer - Internal. Only to be used through TI provided API."]
pub type CompvalW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adcen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Enable = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Disable = 0,
}
impl From<Adcen> for bool {
    #[inline(always)]
    fn from(variant: Adcen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADCEN` reader - Internal. Only to be used through TI provided API."]
pub type AdcenR = crate::BitReader<Adcen>;
impl AdcenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adcen {
        match self.bits {
            true => Adcen::Enable,
            false => Adcen::Disable,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Adcen::Enable
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Adcen::Disable
    }
}
#[doc = "Field `ADCEN` writer - Internal. Only to be used through TI provided API."]
pub type AdcenW<'a, REG> = crate::BitWriter<'a, REG, Adcen>;
impl<'a, REG> AdcenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Adcen::Enable)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Adcen::Disable)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Peakdeten {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Enable = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Disable = 0,
}
impl From<Peakdeten> for bool {
    #[inline(always)]
    fn from(variant: Peakdeten) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PEAKDETEN` reader - Internal. Only to be used through TI provided API."]
pub type PeakdetenR = crate::BitReader<Peakdeten>;
impl PeakdetenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Peakdeten {
        match self.bits {
            true => Peakdeten::Enable,
            false => Peakdeten::Disable,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Peakdeten::Enable
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Peakdeten::Disable
    }
}
#[doc = "Field `PEAKDETEN` writer - Internal. Only to be used through TI provided API."]
pub type PeakdetenW<'a, REG> = crate::BitWriter<'a, REG, Peakdeten>;
impl<'a, REG> PeakdetenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Peakdeten::Enable)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Peakdeten::Disable)
    }
}
#[doc = "Field `SWOVR` reader - Internal. Only to be used through TI provided API."]
pub type SwovrR = crate::BitReader;
#[doc = "Field `SWOVR` writer - Internal. Only to be used through TI provided API."]
pub type SwovrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sarstrt(&self) -> SarstrtR {
        SarstrtR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn compstrt(&self) -> CompstrtR {
        CompstrtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn srcsel(&self) -> SrcselR {
        SrcselR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn compval(&self) -> CompvalR {
        CompvalR::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcen(&self) -> AdcenR {
        AdcenR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peakdeten(&self) -> PeakdetenR {
        PeakdetenR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swovr(&self) -> SwovrR {
        SwovrR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sarstrt(&mut self) -> SarstrtW<AmpadcctlSpec> {
        SarstrtW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn compstrt(&mut self) -> CompstrtW<AmpadcctlSpec> {
        CompstrtW::new(self, 1)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn srcsel(&mut self) -> SrcselW<AmpadcctlSpec> {
        SrcselW::new(self, 4)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn compval(&mut self) -> CompvalW<AmpadcctlSpec> {
        CompvalW::new(self, 8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adcen(&mut self) -> AdcenW<AmpadcctlSpec> {
        AdcenW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn peakdeten(&mut self) -> PeakdetenW<AmpadcctlSpec> {
        PeakdetenW::new(self, 17)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swovr(&mut self) -> SwovrW<AmpadcctlSpec> {
        SwovrW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ampadcctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ampadcctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AmpadcctlSpec;
impl crate::RegisterSpec for AmpadcctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ampadcctl::R`](R) reader structure"]
impl crate::Readable for AmpadcctlSpec {}
#[doc = "`write(|w| ..)` method takes [`ampadcctl::W`](W) writer structure"]
impl crate::Writable for AmpadcctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets AMPADCCTL to value 0"]
impl crate::Resettable for AmpadcctlSpec {
    const RESET_VALUE: u32 = 0;
}
