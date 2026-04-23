#[doc = "Register `DEMMAFI0` reader"]
pub type R = crate::R<Demmafi0Spec>;
#[doc = "Register `DEMMAFI0` writer"]
pub type W = crate::W<Demmafi0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum C0c8 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<C0c8> for u8 {
    #[inline(always)]
    fn from(variant: C0c8) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for C0c8 {
    type Ux = u8;
}
impl crate::IsEnum for C0c8 {}
#[doc = "Field `C0C8` reader - Internal. Only to be used through TI provided API."]
pub type C0c8R = crate::FieldReader<C0c8>;
impl C0c8R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<C0c8> {
        match self.bits {
            255 => Some(C0c8::Allones),
            0 => Some(C0c8::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == C0c8::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == C0c8::Allzeros
    }
}
#[doc = "Field `C0C8` writer - Internal. Only to be used through TI provided API."]
pub type C0c8W<'a, REG> = crate::FieldWriter<'a, REG, 8, C0c8>;
impl<'a, REG> C0c8W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(C0c8::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(C0c8::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum C1c7 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<C1c7> for u8 {
    #[inline(always)]
    fn from(variant: C1c7) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for C1c7 {
    type Ux = u8;
}
impl crate::IsEnum for C1c7 {}
#[doc = "Field `C1C7` reader - Internal. Only to be used through TI provided API."]
pub type C1c7R = crate::FieldReader<C1c7>;
impl C1c7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<C1c7> {
        match self.bits {
            255 => Some(C1c7::Allones),
            0 => Some(C1c7::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == C1c7::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == C1c7::Allzeros
    }
}
#[doc = "Field `C1C7` writer - Internal. Only to be used through TI provided API."]
pub type C1c7W<'a, REG> = crate::FieldWriter<'a, REG, 8, C1c7>;
impl<'a, REG> C1c7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(C1c7::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(C1c7::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c0c8(&self) -> C0c8R {
        C0c8R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1c7(&self) -> C1c7R {
        C1c7R::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c0c8(&mut self) -> C0c8W<Demmafi0Spec> {
        C0c8W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1c7(&mut self) -> C1c7W<Demmafi0Spec> {
        C1c7W::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafi0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafi0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demmafi0Spec;
impl crate::RegisterSpec for Demmafi0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demmafi0::R`](R) reader structure"]
impl crate::Readable for Demmafi0Spec {}
#[doc = "`write(|w| ..)` method takes [`demmafi0::W`](W) writer structure"]
impl crate::Writable for Demmafi0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMMAFI0 to value 0"]
impl crate::Resettable for Demmafi0Spec {
    const RESET_VALUE: u32 = 0;
}
