#[doc = "Register `DTX9` reader"]
pub type R = crate::R<Dtx9Spec>;
#[doc = "Register `DTX9` writer"]
pub type W = crate::W<Dtx9Spec>;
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
    pub fn shp18(&self) -> Shp18R {
        Shp18R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp19(&self) -> Shp19R {
        Shp19R::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp18(&mut self) -> Shp18W<Dtx9Spec> {
        Shp18W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp19(&mut self) -> Shp19W<Dtx9Spec> {
        Shp19W::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx9::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx9::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtx9Spec;
impl crate::RegisterSpec for Dtx9Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtx9::R`](R) reader structure"]
impl crate::Readable for Dtx9Spec {}
#[doc = "`write(|w| ..)` method takes [`dtx9::W`](W) writer structure"]
impl crate::Writable for Dtx9Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTX9 to value 0"]
impl crate::Resettable for Dtx9Spec {
    const RESET_VALUE: u32 = 0;
}
