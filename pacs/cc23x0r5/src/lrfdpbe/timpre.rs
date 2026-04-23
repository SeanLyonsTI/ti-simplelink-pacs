#[doc = "Register `TIMPRE` reader"]
pub type R = crate::R<TimpreSpec>;
#[doc = "Register `TIMPRE` writer"]
pub type W = crate::W<TimpreSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pre0 {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Div64 = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoDiv = 0,
}
impl From<Pre0> for u8 {
    #[inline(always)]
    fn from(variant: Pre0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pre0 {
    type Ux = u8;
}
impl crate::IsEnum for Pre0 {}
#[doc = "Field `PRE0` reader - Internal. Only to be used through TI provided API."]
pub type Pre0R = crate::FieldReader<Pre0>;
impl Pre0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pre0> {
        match self.bits {
            63 => Some(Pre0::Div64),
            0 => Some(Pre0::NoDiv),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Pre0::Div64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_no_div(&self) -> bool {
        *self == Pre0::NoDiv
    }
}
#[doc = "Field `PRE0` writer - Internal. Only to be used through TI provided API."]
pub type Pre0W<'a, REG> = crate::FieldWriter<'a, REG, 6, Pre0>;
impl<'a, REG> Pre0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Pre0::Div64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_div(self) -> &'a mut crate::W<REG> {
        self.variant(Pre0::NoDiv)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pre1 {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Div64 = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoDiv = 0,
}
impl From<Pre1> for u8 {
    #[inline(always)]
    fn from(variant: Pre1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pre1 {
    type Ux = u8;
}
impl crate::IsEnum for Pre1 {}
#[doc = "Field `PRE1` reader - Internal. Only to be used through TI provided API."]
pub type Pre1R = crate::FieldReader<Pre1>;
impl Pre1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pre1> {
        match self.bits {
            63 => Some(Pre1::Div64),
            0 => Some(Pre1::NoDiv),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Pre1::Div64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_no_div(&self) -> bool {
        *self == Pre1::NoDiv
    }
}
#[doc = "Field `PRE1` writer - Internal. Only to be used through TI provided API."]
pub type Pre1W<'a, REG> = crate::FieldWriter<'a, REG, 6, Pre1>;
impl<'a, REG> Pre1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Pre1::Div64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_div(self) -> &'a mut crate::W<REG> {
        self.variant(Pre1::NoDiv)
    }
}
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pre0(&self) -> Pre0R {
        Pre0R::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pre1(&self) -> Pre1R {
        Pre1R::new(((self.bits >> 8) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pre0(&mut self) -> Pre0W<TimpreSpec> {
        Pre0W::new(self, 0)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pre1(&mut self) -> Pre1W<TimpreSpec> {
        Pre1W::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timpre::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timpre::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimpreSpec;
impl crate::RegisterSpec for TimpreSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timpre::R`](R) reader structure"]
impl crate::Readable for TimpreSpec {}
#[doc = "`write(|w| ..)` method takes [`timpre::W`](W) writer structure"]
impl crate::Writable for TimpreSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TIMPRE to value 0"]
impl crate::Resettable for TimpreSpec {
    const RESET_VALUE: u32 = 0;
}
