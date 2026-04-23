#[doc = "Register `DEMMAFI2_DEMMAFI1` reader"]
pub type R = crate::R<Demmafi2Demmafi1Spec>;
#[doc = "Register `DEMMAFI2_DEMMAFI1` writer"]
pub type W = crate::W<Demmafi2Demmafi1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum C2c6 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<C2c6> for u8 {
    #[inline(always)]
    fn from(variant: C2c6) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for C2c6 {
    type Ux = u8;
}
impl crate::IsEnum for C2c6 {}
#[doc = "Field `C2C6` reader - Internal. Only to be used through TI provided API."]
pub type C2c6R = crate::FieldReader<C2c6>;
impl C2c6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<C2c6> {
        match self.bits {
            255 => Some(C2c6::Allones),
            0 => Some(C2c6::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == C2c6::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == C2c6::Allzeros
    }
}
#[doc = "Field `C2C6` writer - Internal. Only to be used through TI provided API."]
pub type C2c6W<'a, REG> = crate::FieldWriter<'a, REG, 8, C2c6>;
impl<'a, REG> C2c6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(C2c6::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(C2c6::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum C3c5 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<C3c5> for u8 {
    #[inline(always)]
    fn from(variant: C3c5) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for C3c5 {
    type Ux = u8;
}
impl crate::IsEnum for C3c5 {}
#[doc = "Field `C3C5` reader - Internal. Only to be used through TI provided API."]
pub type C3c5R = crate::FieldReader<C3c5>;
impl C3c5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<C3c5> {
        match self.bits {
            255 => Some(C3c5::Allones),
            0 => Some(C3c5::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == C3c5::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == C3c5::Allzeros
    }
}
#[doc = "Field `C3C5` writer - Internal. Only to be used through TI provided API."]
pub type C3c5W<'a, REG> = crate::FieldWriter<'a, REG, 8, C3c5>;
impl<'a, REG> C3c5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(C3c5::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(C3c5::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum C4 {
    #[doc = "511: Internal. Only to be used through TI provided API."]
    Allones = 511,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<C4> for u16 {
    #[inline(always)]
    fn from(variant: C4) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for C4 {
    type Ux = u16;
}
impl crate::IsEnum for C4 {}
#[doc = "Field `C4` reader - Internal. Only to be used through TI provided API."]
pub type C4R = crate::FieldReader<C4>;
impl C4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<C4> {
        match self.bits {
            511 => Some(C4::Allones),
            0 => Some(C4::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == C4::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == C4::Allzeros
    }
}
#[doc = "Field `C4` writer - Internal. Only to be used through TI provided API."]
pub type C4W<'a, REG> = crate::FieldWriter<'a, REG, 9, C4>;
impl<'a, REG> C4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(C4::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(C4::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c2c6(&self) -> C2c6R {
        C2c6R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c3c5(&self) -> C3c5R {
        C3c5R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c4(&self) -> C4R {
        C4R::new(((self.bits >> 16) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c2c6(&mut self) -> C2c6W<Demmafi2Demmafi1Spec> {
        C2c6W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c3c5(&mut self) -> C3c5W<Demmafi2Demmafi1Spec> {
        C3c5W::new(self, 8)
    }
    #[doc = "Bits 16:24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c4(&mut self) -> C4W<Demmafi2Demmafi1Spec> {
        C4W::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi2_demmafi1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi2_demmafi1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demmafi2Demmafi1Spec;
impl crate::RegisterSpec for Demmafi2Demmafi1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demmafi2_demmafi1::R`](R) reader structure"]
impl crate::Readable for Demmafi2Demmafi1Spec {}
#[doc = "`write(|w| ..)` method takes [`demmafi2_demmafi1::W`](W) writer structure"]
impl crate::Writable for Demmafi2Demmafi1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMMAFI2_DEMMAFI1 to value 0"]
impl crate::Resettable for Demmafi2Demmafi1Spec {
    const RESET_VALUE: u32 = 0;
}
