#[doc = "Register `DTX7` reader"]
pub type R = crate::R<Dtx7Spec>;
#[doc = "Register `DTX7` writer"]
pub type W = crate::W<Dtx7Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp14 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp14> for u8 {
    #[inline(always)]
    fn from(variant: Shp14) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp14 {
    type Ux = u8;
}
impl crate::IsEnum for Shp14 {}
#[doc = "Field `SHP14` reader - Internal. Only to be used through TI provided API."]
pub type Shp14R = crate::FieldReader<Shp14>;
impl Shp14R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp14> {
        match self.bits {
            255 => Some(Shp14::Allones),
            0 => Some(Shp14::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp14::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp14::Allzeros
    }
}
#[doc = "Field `SHP14` writer - Internal. Only to be used through TI provided API."]
pub type Shp14W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp14>;
impl<'a, REG> Shp14W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp14::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp14::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp15 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp15> for u8 {
    #[inline(always)]
    fn from(variant: Shp15) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp15 {
    type Ux = u8;
}
impl crate::IsEnum for Shp15 {}
#[doc = "Field `SHP15` reader - Internal. Only to be used through TI provided API."]
pub type Shp15R = crate::FieldReader<Shp15>;
impl Shp15R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp15> {
        match self.bits {
            255 => Some(Shp15::Allones),
            0 => Some(Shp15::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp15::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp15::Allzeros
    }
}
#[doc = "Field `SHP15` writer - Internal. Only to be used through TI provided API."]
pub type Shp15W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp15>;
impl<'a, REG> Shp15W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp15::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp15::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp14(&self) -> Shp14R {
        Shp14R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp15(&self) -> Shp15R {
        Shp15R::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp14(&mut self) -> Shp14W<Dtx7Spec> {
        Shp14W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp15(&mut self) -> Shp15W<Dtx7Spec> {
        Shp15W::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx7::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx7::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtx7Spec;
impl crate::RegisterSpec for Dtx7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtx7::R`](R) reader structure"]
impl crate::Readable for Dtx7Spec {}
#[doc = "`write(|w| ..)` method takes [`dtx7::W`](W) writer structure"]
impl crate::Writable for Dtx7Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTX7 to value 0"]
impl crate::Resettable for Dtx7Spec {
    const RESET_VALUE: u32 = 0;
}
