#[doc = "Register `GAINCTL_RSSIOFFSET` reader"]
pub type R = crate::R<GainctlRssioffsetSpec>;
#[doc = "Register `GAINCTL_RSSIOFFSET` writer"]
pub type W = crate::W<GainctlRssioffsetSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Val {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u8 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u8;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            255 => Some(Val::Allones),
            0 => Some(Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Val::Allzeros
    }
}
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 8, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bde1dvga {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Gain8 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Gain4 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Gain2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Gain1 = 0,
}
impl From<Bde1dvga> for u8 {
    #[inline(always)]
    fn from(variant: Bde1dvga) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bde1dvga {
    type Ux = u8;
}
impl crate::IsEnum for Bde1dvga {}
#[doc = "Field `BDE1DVGA` reader - Internal. Only to be used through TI provided API."]
pub type Bde1dvgaR = crate::FieldReader<Bde1dvga>;
impl Bde1dvgaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bde1dvga {
        match self.bits {
            3 => Bde1dvga::Gain8,
            2 => Bde1dvga::Gain4,
            1 => Bde1dvga::Gain2,
            0 => Bde1dvga::Gain1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain8(&self) -> bool {
        *self == Bde1dvga::Gain8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain4(&self) -> bool {
        *self == Bde1dvga::Gain4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain2(&self) -> bool {
        *self == Bde1dvga::Gain2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain1(&self) -> bool {
        *self == Bde1dvga::Gain1
    }
}
#[doc = "Field `BDE1DVGA` writer - Internal. Only to be used through TI provided API."]
pub type Bde1dvgaW<'a, REG> = crate::FieldWriter<'a, REG, 2, Bde1dvga, crate::Safe>;
impl<'a, REG> Bde1dvgaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain8(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1dvga::Gain8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain4(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1dvga::Gain4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain2(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1dvga::Gain2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain1(self) -> &'a mut crate::W<REG> {
        self.variant(Bde1dvga::Gain1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bde2dvga {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Gain8 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Gain4 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Gain2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Gain1 = 0,
}
impl From<Bde2dvga> for u8 {
    #[inline(always)]
    fn from(variant: Bde2dvga) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bde2dvga {
    type Ux = u8;
}
impl crate::IsEnum for Bde2dvga {}
#[doc = "Field `BDE2DVGA` reader - Internal. Only to be used through TI provided API."]
pub type Bde2dvgaR = crate::FieldReader<Bde2dvga>;
impl Bde2dvgaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bde2dvga {
        match self.bits {
            3 => Bde2dvga::Gain8,
            2 => Bde2dvga::Gain4,
            1 => Bde2dvga::Gain2,
            0 => Bde2dvga::Gain1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain8(&self) -> bool {
        *self == Bde2dvga::Gain8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain4(&self) -> bool {
        *self == Bde2dvga::Gain4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain2(&self) -> bool {
        *self == Bde2dvga::Gain2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gain1(&self) -> bool {
        *self == Bde2dvga::Gain1
    }
}
#[doc = "Field `BDE2DVGA` writer - Internal. Only to be used through TI provided API."]
pub type Bde2dvgaW<'a, REG> = crate::FieldWriter<'a, REG, 2, Bde2dvga, crate::Safe>;
impl<'a, REG> Bde2dvgaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain8(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2dvga::Gain8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain4(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2dvga::Gain4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain2(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2dvga::Gain2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gain1(self) -> &'a mut crate::W<REG> {
        self.variant(Bde2dvga::Gain1)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1dvga(&self) -> Bde1dvgaR {
        Bde1dvgaR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde2dvga(&self) -> Bde2dvgaR {
        Bde2dvgaR::new(((self.bits >> 18) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<GainctlRssioffsetSpec> {
        ValW::new(self, 0)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bde1dvga(&mut self) -> Bde1dvgaW<GainctlRssioffsetSpec> {
        Bde1dvgaW::new(self, 16)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bde2dvga(&mut self) -> Bde2dvgaW<GainctlRssioffsetSpec> {
        Bde2dvgaW::new(self, 18)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gainctl_rssioffset::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gainctl_rssioffset::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GainctlRssioffsetSpec;
impl crate::RegisterSpec for GainctlRssioffsetSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gainctl_rssioffset::R`](R) reader structure"]
impl crate::Readable for GainctlRssioffsetSpec {}
#[doc = "`write(|w| ..)` method takes [`gainctl_rssioffset::W`](W) writer structure"]
impl crate::Writable for GainctlRssioffsetSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets GAINCTL_RSSIOFFSET to value 0"]
impl crate::Resettable for GainctlRssioffsetSpec {
    const RESET_VALUE: u32 = 0;
}
