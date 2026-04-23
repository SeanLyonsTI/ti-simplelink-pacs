#[doc = "Register `DTX2` reader"]
pub type R = crate::R<Dtx2Spec>;
#[doc = "Register `DTX2` writer"]
pub type W = crate::W<Dtx2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp4 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp4> for u8 {
    #[inline(always)]
    fn from(variant: Shp4) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp4 {
    type Ux = u8;
}
impl crate::IsEnum for Shp4 {}
#[doc = "Field `SHP4` reader - Internal. Only to be used through TI provided API."]
pub type Shp4R = crate::FieldReader<Shp4>;
impl Shp4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp4> {
        match self.bits {
            255 => Some(Shp4::Allones),
            0 => Some(Shp4::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp4::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp4::Allzeros
    }
}
#[doc = "Field `SHP4` writer - Internal. Only to be used through TI provided API."]
pub type Shp4W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp4>;
impl<'a, REG> Shp4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp4::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp4::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp5 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp5> for u8 {
    #[inline(always)]
    fn from(variant: Shp5) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp5 {
    type Ux = u8;
}
impl crate::IsEnum for Shp5 {}
#[doc = "Field `SHP5` reader - Internal. Only to be used through TI provided API."]
pub type Shp5R = crate::FieldReader<Shp5>;
impl Shp5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp5> {
        match self.bits {
            255 => Some(Shp5::Allones),
            0 => Some(Shp5::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp5::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp5::Allzeros
    }
}
#[doc = "Field `SHP5` writer - Internal. Only to be used through TI provided API."]
pub type Shp5W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp5>;
impl<'a, REG> Shp5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp5::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp5::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp4(&self) -> Shp4R {
        Shp4R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp5(&self) -> Shp5R {
        Shp5R::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp4(&mut self) -> Shp4W<Dtx2Spec> {
        Shp4W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp5(&mut self) -> Shp5W<Dtx2Spec> {
        Shp5W::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtx2Spec;
impl crate::RegisterSpec for Dtx2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtx2::R`](R) reader structure"]
impl crate::Readable for Dtx2Spec {}
#[doc = "`write(|w| ..)` method takes [`dtx2::W`](W) writer structure"]
impl crate::Writable for Dtx2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTX2 to value 0"]
impl crate::Resettable for Dtx2Spec {
    const RESET_VALUE: u32 = 0;
}
