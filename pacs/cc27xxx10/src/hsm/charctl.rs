#[doc = "Register `CHARCTL` reader"]
pub type R = crate::R<CharctlSpec>;
#[doc = "Register `CHARCTL` writer"]
pub type W = crate::W<CharctlSpec>;
#[doc = "Enables` characterization\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum En {
    #[doc = "1: Enabled"]
    En = 1,
    #[doc = "0: Disabled"]
    Dis = 0,
}
impl From<En> for bool {
    #[inline(always)]
    fn from(variant: En) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EN` reader - Enables` characterization"]
pub type EnR = crate::BitReader<En>;
impl EnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> En {
        match self.bits {
            true => En::En,
            false => En::Dis,
        }
    }
    #[doc = "Enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == En::En
    }
    #[doc = "Disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == En::Dis
    }
}
#[doc = "Field `EN` writer - Enables` characterization"]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG, En>;
impl<'a, REG> EnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(En::En)
    }
    #[doc = "Disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(En::Dis)
    }
}
#[doc = "Enables selected FRO\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Froen {
    #[doc = "1: Enabled"]
    En = 1,
    #[doc = "0: Disabled"]
    Dis = 0,
}
impl From<Froen> for bool {
    #[inline(always)]
    fn from(variant: Froen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FROEN` reader - Enables selected FRO"]
pub type FroenR = crate::BitReader<Froen>;
impl FroenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Froen {
        match self.bits {
            true => Froen::En,
            false => Froen::Dis,
        }
    }
    #[doc = "Enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Froen::En
    }
    #[doc = "Disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Froen::Dis
    }
}
#[doc = "Field `FROEN` writer - Enables selected FRO"]
pub type FroenW<'a, REG> = crate::BitWriter<'a, REG, Froen>;
impl<'a, REG> FroenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Froen::En)
    }
    #[doc = "Disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Froen::Dis)
    }
}
#[doc = "Selects delay in target FRO.This input must only be changed when CHARCTL.FROEN = 0\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dlysel {
    #[doc = "1: Selects a tap on the approx. 95% of full length"]
    Tap95 = 1,
    #[doc = "0: Selects the full chain length"]
    Full = 0,
}
impl From<Dlysel> for bool {
    #[inline(always)]
    fn from(variant: Dlysel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DLYSEL` reader - Selects delay in target FRO.This input must only be changed when CHARCTL.FROEN = 0"]
pub type DlyselR = crate::BitReader<Dlysel>;
impl DlyselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dlysel {
        match self.bits {
            true => Dlysel::Tap95,
            false => Dlysel::Full,
        }
    }
    #[doc = "Selects a tap on the approx. 95% of full length"]
    #[inline(always)]
    pub fn is_tap95(&self) -> bool {
        *self == Dlysel::Tap95
    }
    #[doc = "Selects the full chain length"]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == Dlysel::Full
    }
}
#[doc = "Field `DLYSEL` writer - Selects delay in target FRO.This input must only be changed when CHARCTL.FROEN = 0"]
pub type DlyselW<'a, REG> = crate::BitWriter<'a, REG, Dlysel>;
impl<'a, REG> DlyselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Selects a tap on the approx. 95% of full length"]
    #[inline(always)]
    pub fn tap95(self) -> &'a mut crate::W<REG> {
        self.variant(Dlysel::Tap95)
    }
    #[doc = "Selects the full chain length"]
    #[inline(always)]
    pub fn full(self) -> &'a mut crate::W<REG> {
        self.variant(Dlysel::Full)
    }
}
#[doc = "Field `FROSEL` reader - Selects FRO to characterize"]
pub type FroselR = crate::FieldReader;
#[doc = "Field `FROSEL` writer - Selects FRO to characterize"]
pub type FroselW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bit 0 - Enables` characterization"]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enables selected FRO"]
    #[inline(always)]
    pub fn froen(&self) -> FroenR {
        FroenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Selects delay in target FRO.This input must only be changed when CHARCTL.FROEN = 0"]
    #[inline(always)]
    pub fn dlysel(&self) -> DlyselR {
        DlyselR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 8:12 - Selects FRO to characterize"]
    #[inline(always)]
    pub fn frosel(&self) -> FroselR {
        FroselR::new(((self.bits >> 8) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Enables` characterization"]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<CharctlSpec> {
        EnW::new(self, 0)
    }
    #[doc = "Bit 1 - Enables selected FRO"]
    #[inline(always)]
    #[must_use]
    pub fn froen(&mut self) -> FroenW<CharctlSpec> {
        FroenW::new(self, 1)
    }
    #[doc = "Bit 2 - Selects delay in target FRO.This input must only be changed when CHARCTL.FROEN = 0"]
    #[inline(always)]
    #[must_use]
    pub fn dlysel(&mut self) -> DlyselW<CharctlSpec> {
        DlyselW::new(self, 2)
    }
    #[doc = "Bits 8:12 - Selects FRO to characterize"]
    #[inline(always)]
    #[must_use]
    pub fn frosel(&mut self) -> FroselW<CharctlSpec> {
        FroselW::new(self, 8)
    }
}
#[doc = "Characterization Controls for FRO\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`charctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`charctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CharctlSpec;
impl crate::RegisterSpec for CharctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`charctl::R`](R) reader structure"]
impl crate::Readable for CharctlSpec {}
#[doc = "`write(|w| ..)` method takes [`charctl::W`](W) writer structure"]
impl crate::Writable for CharctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CHARCTL to value 0"]
impl crate::Resettable for CharctlSpec {
    const RESET_VALUE: u32 = 0;
}
