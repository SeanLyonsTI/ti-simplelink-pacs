#[doc = "Register `DTX9_DTX8` reader"]
pub type R = crate::R<Dtx9Dtx8Spec>;
#[doc = "Register `DTX9_DTX8` writer"]
pub type W = crate::W<Dtx9Dtx8Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp16 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp16> for u8 {
    #[inline(always)]
    fn from(variant: Shp16) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp16 {
    type Ux = u8;
}
impl crate::IsEnum for Shp16 {}
#[doc = "Field `SHP16` reader - Internal. Only to be used through TI provided API."]
pub type Shp16R = crate::FieldReader<Shp16>;
impl Shp16R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp16> {
        match self.bits {
            255 => Some(Shp16::Allones),
            0 => Some(Shp16::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp16::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp16::Allzeros
    }
}
#[doc = "Field `SHP16` writer - Internal. Only to be used through TI provided API."]
pub type Shp16W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp16>;
impl<'a, REG> Shp16W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp16::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp16::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp17 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp17> for u8 {
    #[inline(always)]
    fn from(variant: Shp17) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp17 {
    type Ux = u8;
}
impl crate::IsEnum for Shp17 {}
#[doc = "Field `SHP17` reader - Internal. Only to be used through TI provided API."]
pub type Shp17R = crate::FieldReader<Shp17>;
impl Shp17R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp17> {
        match self.bits {
            255 => Some(Shp17::Allones),
            0 => Some(Shp17::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp17::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp17::Allzeros
    }
}
#[doc = "Field `SHP17` writer - Internal. Only to be used through TI provided API."]
pub type Shp17W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp17>;
impl<'a, REG> Shp17W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp17::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp17::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp18 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp18> for u8 {
    #[inline(always)]
    fn from(variant: Shp18) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp18 {
    type Ux = u8;
}
impl crate::IsEnum for Shp18 {}
#[doc = "Field `SHP18` reader - Internal. Only to be used through TI provided API."]
pub type Shp18R = crate::FieldReader<Shp18>;
impl Shp18R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp18> {
        match self.bits {
            255 => Some(Shp18::Allones),
            0 => Some(Shp18::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp18::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp18::Allzeros
    }
}
#[doc = "Field `SHP18` writer - Internal. Only to be used through TI provided API."]
pub type Shp18W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp18>;
impl<'a, REG> Shp18W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp18::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp18::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp19 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp19> for u8 {
    #[inline(always)]
    fn from(variant: Shp19) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp19 {
    type Ux = u8;
}
impl crate::IsEnum for Shp19 {}
#[doc = "Field `SHP19` reader - Internal. Only to be used through TI provided API."]
pub type Shp19R = crate::FieldReader<Shp19>;
impl Shp19R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp19> {
        match self.bits {
            255 => Some(Shp19::Allones),
            0 => Some(Shp19::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp19::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp19::Allzeros
    }
}
#[doc = "Field `SHP19` writer - Internal. Only to be used through TI provided API."]
pub type Shp19W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp19>;
impl<'a, REG> Shp19W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp19::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp19::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp16(&self) -> Shp16R {
        Shp16R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp17(&self) -> Shp17R {
        Shp17R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp18(&self) -> Shp18R {
        Shp18R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp19(&self) -> Shp19R {
        Shp19R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp16(&mut self) -> Shp16W<Dtx9Dtx8Spec> {
        Shp16W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp17(&mut self) -> Shp17W<Dtx9Dtx8Spec> {
        Shp17W::new(self, 8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp18(&mut self) -> Shp18W<Dtx9Dtx8Spec> {
        Shp18W::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp19(&mut self) -> Shp19W<Dtx9Dtx8Spec> {
        Shp19W::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx9_dtx8::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx9_dtx8::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtx9Dtx8Spec;
impl crate::RegisterSpec for Dtx9Dtx8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtx9_dtx8::R`](R) reader structure"]
impl crate::Readable for Dtx9Dtx8Spec {}
#[doc = "`write(|w| ..)` method takes [`dtx9_dtx8::W`](W) writer structure"]
impl crate::Writable for Dtx9Dtx8Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTX9_DTX8 to value 0"]
impl crate::Resettable for Dtx9Dtx8Spec {
    const RESET_VALUE: u32 = 0;
}
