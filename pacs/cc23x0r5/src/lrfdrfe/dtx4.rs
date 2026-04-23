#[doc = "Register `DTX4` reader"]
pub type R = crate::R<Dtx4Spec>;
#[doc = "Register `DTX4` writer"]
pub type W = crate::W<Dtx4Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp8 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp8> for u8 {
    #[inline(always)]
    fn from(variant: Shp8) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp8 {
    type Ux = u8;
}
impl crate::IsEnum for Shp8 {}
#[doc = "Field `SHP8` reader - Internal. Only to be used through TI provided API."]
pub type Shp8R = crate::FieldReader<Shp8>;
impl Shp8R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp8> {
        match self.bits {
            255 => Some(Shp8::Allones),
            0 => Some(Shp8::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp8::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp8::Allzeros
    }
}
#[doc = "Field `SHP8` writer - Internal. Only to be used through TI provided API."]
pub type Shp8W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp8>;
impl<'a, REG> Shp8W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp8::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp8::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp9 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp9> for u8 {
    #[inline(always)]
    fn from(variant: Shp9) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp9 {
    type Ux = u8;
}
impl crate::IsEnum for Shp9 {}
#[doc = "Field `SHP9` reader - Internal. Only to be used through TI provided API."]
pub type Shp9R = crate::FieldReader<Shp9>;
impl Shp9R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp9> {
        match self.bits {
            255 => Some(Shp9::Allones),
            0 => Some(Shp9::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp9::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp9::Allzeros
    }
}
#[doc = "Field `SHP9` writer - Internal. Only to be used through TI provided API."]
pub type Shp9W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp9>;
impl<'a, REG> Shp9W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp9::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp9::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp8(&self) -> Shp8R {
        Shp8R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp9(&self) -> Shp9R {
        Shp9R::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp8(&mut self) -> Shp8W<Dtx4Spec> {
        Shp8W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp9(&mut self) -> Shp9W<Dtx4Spec> {
        Shp9W::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx4::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx4::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtx4Spec;
impl crate::RegisterSpec for Dtx4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtx4::R`](R) reader structure"]
impl crate::Readable for Dtx4Spec {}
#[doc = "`write(|w| ..)` method takes [`dtx4::W`](W) writer structure"]
impl crate::Writable for Dtx4Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTX4 to value 0"]
impl crate::Resettable for Dtx4Spec {
    const RESET_VALUE: u32 = 0;
}
