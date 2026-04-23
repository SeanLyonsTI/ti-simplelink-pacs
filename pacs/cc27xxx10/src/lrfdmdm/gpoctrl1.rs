#[doc = "Register `GPOCTRL1` reader"]
pub type R = crate::R<Gpoctrl1Spec>;
#[doc = "Register `GPOCTRL1` writer"]
pub type W = crate::W<Gpoctrl1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sw {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Sw> for u8 {
    #[inline(always)]
    fn from(variant: Sw) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sw {
    type Ux = u8;
}
impl crate::IsEnum for Sw {}
#[doc = "Field `SW` reader - Internal. Only to be used through TI provided API."]
pub type SwR = crate::FieldReader<Sw>;
impl SwR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sw> {
        match self.bits {
            1 => Some(Sw::One),
            0 => Some(Sw::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Sw::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Sw::Zero
    }
}
#[doc = "Field `SW` writer - Internal. Only to be used through TI provided API."]
pub type SwW<'a, REG> = crate::FieldWriter<'a, REG, 8, Sw>;
impl<'a, REG> SwW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Sw::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Sw::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hwclkmux0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Hwclkmux0> for u8 {
    #[inline(always)]
    fn from(variant: Hwclkmux0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hwclkmux0 {
    type Ux = u8;
}
impl crate::IsEnum for Hwclkmux0 {}
#[doc = "Field `HWCLKMUX0` reader - Internal. Only to be used through TI provided API."]
pub type Hwclkmux0R = crate::FieldReader<Hwclkmux0>;
impl Hwclkmux0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Hwclkmux0> {
        match self.bits {
            1 => Some(Hwclkmux0::One),
            0 => Some(Hwclkmux0::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Hwclkmux0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Hwclkmux0::Zero
    }
}
#[doc = "Field `HWCLKMUX0` writer - Internal. Only to be used through TI provided API."]
pub type Hwclkmux0W<'a, REG> = crate::FieldWriter<'a, REG, 3, Hwclkmux0>;
impl<'a, REG> Hwclkmux0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkmux0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkmux0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hwclkmux1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Hwclkmux1> for u8 {
    #[inline(always)]
    fn from(variant: Hwclkmux1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hwclkmux1 {
    type Ux = u8;
}
impl crate::IsEnum for Hwclkmux1 {}
#[doc = "Field `HWCLKMUX1` reader - Internal. Only to be used through TI provided API."]
pub type Hwclkmux1R = crate::FieldReader<Hwclkmux1>;
impl Hwclkmux1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Hwclkmux1> {
        match self.bits {
            1 => Some(Hwclkmux1::One),
            0 => Some(Hwclkmux1::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Hwclkmux1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Hwclkmux1::Zero
    }
}
#[doc = "Field `HWCLKMUX1` writer - Internal. Only to be used through TI provided API."]
pub type Hwclkmux1W<'a, REG> = crate::FieldWriter<'a, REG, 3, Hwclkmux1>;
impl<'a, REG> Hwclkmux1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkmux1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkmux1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hwclkstretch {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Hwclkstretch> for u8 {
    #[inline(always)]
    fn from(variant: Hwclkstretch) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hwclkstretch {
    type Ux = u8;
}
impl crate::IsEnum for Hwclkstretch {}
#[doc = "Field `HWCLKSTRETCH` reader - Internal. Only to be used through TI provided API."]
pub type HwclkstretchR = crate::FieldReader<Hwclkstretch>;
impl HwclkstretchR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Hwclkstretch> {
        match self.bits {
            1 => Some(Hwclkstretch::One),
            0 => Some(Hwclkstretch::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Hwclkstretch::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Hwclkstretch::Zero
    }
}
#[doc = "Field `HWCLKSTRETCH` writer - Internal. Only to be used through TI provided API."]
pub type HwclkstretchW<'a, REG> = crate::FieldWriter<'a, REG, 2, Hwclkstretch>;
impl<'a, REG> HwclkstretchW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkstretch::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkstretch::Zero)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw(&self) -> SwR {
        SwR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hwclkmux0(&self) -> Hwclkmux0R {
        Hwclkmux0R::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hwclkmux1(&self) -> Hwclkmux1R {
        Hwclkmux1R::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hwclkstretch(&self) -> HwclkstretchR {
        HwclkstretchR::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sw(&mut self) -> SwW<Gpoctrl1Spec> {
        SwW::new(self, 0)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hwclkmux0(&mut self) -> Hwclkmux0W<Gpoctrl1Spec> {
        Hwclkmux0W::new(self, 8)
    }
    #[doc = "Bits 11:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hwclkmux1(&mut self) -> Hwclkmux1W<Gpoctrl1Spec> {
        Hwclkmux1W::new(self, 11)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hwclkstretch(&mut self) -> HwclkstretchW<Gpoctrl1Spec> {
        HwclkstretchW::new(self, 14)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctrl1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctrl1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gpoctrl1Spec;
impl crate::RegisterSpec for Gpoctrl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpoctrl1::R`](R) reader structure"]
impl crate::Readable for Gpoctrl1Spec {}
#[doc = "`write(|w| ..)` method takes [`gpoctrl1::W`](W) writer structure"]
impl crate::Writable for Gpoctrl1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets GPOCTRL1 to value 0"]
impl crate::Resettable for Gpoctrl1Spec {
    const RESET_VALUE: u32 = 0;
}
