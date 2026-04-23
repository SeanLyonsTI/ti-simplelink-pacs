#[doc = "Register `SYSTIMEVTMUX0` reader"]
pub type R = crate::R<Systimevtmux0Spec>;
#[doc = "Register `SYSTIMEVTMUX0` writer"]
pub type W = crate::W<Systimevtmux0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel0 {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sel0> for u8 {
    #[inline(always)]
    fn from(variant: Sel0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel0 {
    type Ux = u8;
}
impl crate::IsEnum for Sel0 {}
#[doc = "Field `SEL0` reader - Internal. Only to be used through TI provided API."]
pub type Sel0R = crate::FieldReader<Sel0>;
impl Sel0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel0> {
        match self.bits {
            63 => Some(Sel0::Allones),
            0 => Some(Sel0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sel0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sel0::Allzeros
    }
}
#[doc = "Field `SEL0` writer - Internal. Only to be used through TI provided API."]
pub type Sel0W<'a, REG> = crate::FieldWriter<'a, REG, 6, Sel0>;
impl<'a, REG> Sel0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sel0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sel0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel1 {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sel1> for u8 {
    #[inline(always)]
    fn from(variant: Sel1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel1 {
    type Ux = u8;
}
impl crate::IsEnum for Sel1 {}
#[doc = "Field `SEL1` reader - Internal. Only to be used through TI provided API."]
pub type Sel1R = crate::FieldReader<Sel1>;
impl Sel1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel1> {
        match self.bits {
            63 => Some(Sel1::Allones),
            0 => Some(Sel1::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sel1::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sel1::Allzeros
    }
}
#[doc = "Field `SEL1` writer - Internal. Only to be used through TI provided API."]
pub type Sel1W<'a, REG> = crate::FieldWriter<'a, REG, 6, Sel1>;
impl<'a, REG> Sel1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sel1::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sel1::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel0(&self) -> Sel0R {
        Sel0R::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel1(&self) -> Sel1R {
        Sel1R::new(((self.bits >> 6) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel0(&mut self) -> Sel0W<Systimevtmux0Spec> {
        Sel0W::new(self, 0)
    }
    #[doc = "Bits 6:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel1(&mut self) -> Sel1W<Systimevtmux0Spec> {
        Sel1W::new(self, 6)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systimevtmux0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`systimevtmux0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Systimevtmux0Spec;
impl crate::RegisterSpec for Systimevtmux0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`systimevtmux0::R`](R) reader structure"]
impl crate::Readable for Systimevtmux0Spec {}
#[doc = "`write(|w| ..)` method takes [`systimevtmux0::W`](W) writer structure"]
impl crate::Writable for Systimevtmux0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SYSTIMEVTMUX0 to value 0"]
impl crate::Resettable for Systimevtmux0Spec {
    const RESET_VALUE: u32 = 0;
}
