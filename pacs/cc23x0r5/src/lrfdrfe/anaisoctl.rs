#[doc = "Register `ANAISOCTL` reader"]
pub type R = crate::R<AnaisoctlSpec>;
#[doc = "Register `ANAISOCTL` writer"]
pub type W = crate::W<AnaisoctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Div2mtdciso {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Isolate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Connect = 0,
}
impl From<Div2mtdciso> for bool {
    #[inline(always)]
    fn from(variant: Div2mtdciso) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIV2MTDCISO` reader - Internal. Only to be used through TI provided API."]
pub type Div2mtdcisoR = crate::BitReader<Div2mtdciso>;
impl Div2mtdcisoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Div2mtdciso {
        match self.bits {
            true => Div2mtdciso::Isolate,
            false => Div2mtdciso::Connect,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_isolate(&self) -> bool {
        *self == Div2mtdciso::Isolate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_connect(&self) -> bool {
        *self == Div2mtdciso::Connect
    }
}
#[doc = "Field `DIV2MTDCISO` writer - Internal. Only to be used through TI provided API."]
pub type Div2mtdcisoW<'a, REG> = crate::BitWriter<'a, REG, Div2mtdciso>;
impl<'a, REG> Div2mtdcisoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn isolate(self) -> &'a mut crate::W<REG> {
        self.variant(Div2mtdciso::Isolate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn connect(self) -> &'a mut crate::W<REG> {
        self.variant(Div2mtdciso::Connect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mtdc2svtiso {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Isolate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Connect = 0,
}
impl From<Mtdc2svtiso> for bool {
    #[inline(always)]
    fn from(variant: Mtdc2svtiso) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MTDC2SVTISO` reader - Internal. Only to be used through TI provided API."]
pub type Mtdc2svtisoR = crate::BitReader<Mtdc2svtiso>;
impl Mtdc2svtisoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mtdc2svtiso {
        match self.bits {
            true => Mtdc2svtiso::Isolate,
            false => Mtdc2svtiso::Connect,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_isolate(&self) -> bool {
        *self == Mtdc2svtiso::Isolate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_connect(&self) -> bool {
        *self == Mtdc2svtiso::Connect
    }
}
#[doc = "Field `MTDC2SVTISO` writer - Internal. Only to be used through TI provided API."]
pub type Mtdc2svtisoW<'a, REG> = crate::BitWriter<'a, REG, Mtdc2svtiso>;
impl<'a, REG> Mtdc2svtisoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn isolate(self) -> &'a mut crate::W<REG> {
        self.variant(Mtdc2svtiso::Isolate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn connect(self) -> &'a mut crate::W<REG> {
        self.variant(Mtdc2svtiso::Connect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Div2ifadciso {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Isolate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Connect = 0,
}
impl From<Div2ifadciso> for bool {
    #[inline(always)]
    fn from(variant: Div2ifadciso) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIV2IFADCISO` reader - Internal. Only to be used through TI provided API."]
pub type Div2ifadcisoR = crate::BitReader<Div2ifadciso>;
impl Div2ifadcisoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Div2ifadciso {
        match self.bits {
            true => Div2ifadciso::Isolate,
            false => Div2ifadciso::Connect,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_isolate(&self) -> bool {
        *self == Div2ifadciso::Isolate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_connect(&self) -> bool {
        *self == Div2ifadciso::Connect
    }
}
#[doc = "Field `DIV2IFADCISO` writer - Internal. Only to be used through TI provided API."]
pub type Div2ifadcisoW<'a, REG> = crate::BitWriter<'a, REG, Div2ifadciso>;
impl<'a, REG> Div2ifadcisoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn isolate(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ifadciso::Isolate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn connect(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ifadciso::Connect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ifadc2svtiso {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Isolate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Connect = 0,
}
impl From<Ifadc2svtiso> for bool {
    #[inline(always)]
    fn from(variant: Ifadc2svtiso) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IFADC2SVTISO` reader - Internal. Only to be used through TI provided API."]
pub type Ifadc2svtisoR = crate::BitReader<Ifadc2svtiso>;
impl Ifadc2svtisoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ifadc2svtiso {
        match self.bits {
            true => Ifadc2svtiso::Isolate,
            false => Ifadc2svtiso::Connect,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_isolate(&self) -> bool {
        *self == Ifadc2svtiso::Isolate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_connect(&self) -> bool {
        *self == Ifadc2svtiso::Connect
    }
}
#[doc = "Field `IFADC2SVTISO` writer - Internal. Only to be used through TI provided API."]
pub type Ifadc2svtisoW<'a, REG> = crate::BitWriter<'a, REG, Ifadc2svtiso>;
impl<'a, REG> Ifadc2svtisoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn isolate(self) -> &'a mut crate::W<REG> {
        self.variant(Ifadc2svtiso::Isolate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn connect(self) -> &'a mut crate::W<REG> {
        self.variant(Ifadc2svtiso::Connect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adcdigrstn {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Active = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Reset = 0,
}
impl From<Adcdigrstn> for bool {
    #[inline(always)]
    fn from(variant: Adcdigrstn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADCDIGRSTN` reader - Internal. Only to be used through TI provided API."]
pub type AdcdigrstnR = crate::BitReader<Adcdigrstn>;
impl AdcdigrstnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adcdigrstn {
        match self.bits {
            true => Adcdigrstn::Active,
            false => Adcdigrstn::Reset,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_active(&self) -> bool {
        *self == Adcdigrstn::Active
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reset(&self) -> bool {
        *self == Adcdigrstn::Reset
    }
}
#[doc = "Field `ADCDIGRSTN` writer - Internal. Only to be used through TI provided API."]
pub type AdcdigrstnW<'a, REG> = crate::BitWriter<'a, REG, Adcdigrstn>;
impl<'a, REG> AdcdigrstnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn active(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdigrstn::Active)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdigrstn::Reset)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2mtdciso(&self) -> Div2mtdcisoR {
        Div2mtdcisoR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mtdc2svtiso(&self) -> Mtdc2svtisoR {
        Mtdc2svtisoR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2ifadciso(&self) -> Div2ifadcisoR {
        Div2ifadcisoR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifadc2svtiso(&self) -> Ifadc2svtisoR {
        Ifadc2svtisoR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcdigrstn(&self) -> AdcdigrstnR {
        AdcdigrstnR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2mtdciso(&mut self) -> Div2mtdcisoW<AnaisoctlSpec> {
        Div2mtdcisoW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mtdc2svtiso(&mut self) -> Mtdc2svtisoW<AnaisoctlSpec> {
        Mtdc2svtisoW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2ifadciso(&mut self) -> Div2ifadcisoW<AnaisoctlSpec> {
        Div2ifadcisoW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifadc2svtiso(&mut self) -> Ifadc2svtisoW<AnaisoctlSpec> {
        Ifadc2svtisoW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adcdigrstn(&mut self) -> AdcdigrstnW<AnaisoctlSpec> {
        AdcdigrstnW::new(self, 4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`anaisoctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`anaisoctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnaisoctlSpec;
impl crate::RegisterSpec for AnaisoctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`anaisoctl::R`](R) reader structure"]
impl crate::Readable for AnaisoctlSpec {}
#[doc = "`write(|w| ..)` method takes [`anaisoctl::W`](W) writer structure"]
impl crate::Writable for AnaisoctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ANAISOCTL to value 0x0f"]
impl crate::Resettable for AnaisoctlSpec {
    const RESET_VALUE: u32 = 0x0f;
}
