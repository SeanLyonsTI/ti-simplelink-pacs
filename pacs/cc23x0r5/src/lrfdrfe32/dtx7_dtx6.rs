#[doc = "Register `DTX7_DTX6` reader"]
pub type R = crate::R<Dtx7Dtx6Spec>;
#[doc = "Register `DTX7_DTX6` writer"]
pub type W = crate::W<Dtx7Dtx6Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp12 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp12> for u8 {
    #[inline(always)]
    fn from(variant: Shp12) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp12 {
    type Ux = u8;
}
impl crate::IsEnum for Shp12 {}
#[doc = "Field `SHP12` reader - Internal. Only to be used through TI provided API."]
pub type Shp12R = crate::FieldReader<Shp12>;
impl Shp12R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp12> {
        match self.bits {
            255 => Some(Shp12::Allones),
            0 => Some(Shp12::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp12::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp12::Allzeros
    }
}
#[doc = "Field `SHP12` writer - Internal. Only to be used through TI provided API."]
pub type Shp12W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp12>;
impl<'a, REG> Shp12W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp12::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp12::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp13 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp13> for u8 {
    #[inline(always)]
    fn from(variant: Shp13) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp13 {
    type Ux = u8;
}
impl crate::IsEnum for Shp13 {}
#[doc = "Field `SHP13` reader - Internal. Only to be used through TI provided API."]
pub type Shp13R = crate::FieldReader<Shp13>;
impl Shp13R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp13> {
        match self.bits {
            255 => Some(Shp13::Allones),
            0 => Some(Shp13::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp13::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp13::Allzeros
    }
}
#[doc = "Field `SHP13` writer - Internal. Only to be used through TI provided API."]
pub type Shp13W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp13>;
impl<'a, REG> Shp13W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp13::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp13::Allzeros)
    }
}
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
    pub fn shp12(&self) -> Shp12R {
        Shp12R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp13(&self) -> Shp13R {
        Shp13R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp14(&self) -> Shp14R {
        Shp14R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp15(&self) -> Shp15R {
        Shp15R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp12(&mut self) -> Shp12W<Dtx7Dtx6Spec> {
        Shp12W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp13(&mut self) -> Shp13W<Dtx7Dtx6Spec> {
        Shp13W::new(self, 8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp14(&mut self) -> Shp14W<Dtx7Dtx6Spec> {
        Shp14W::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp15(&mut self) -> Shp15W<Dtx7Dtx6Spec> {
        Shp15W::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx7_dtx6::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx7_dtx6::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtx7Dtx6Spec;
impl crate::RegisterSpec for Dtx7Dtx6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtx7_dtx6::R`](R) reader structure"]
impl crate::Readable for Dtx7Dtx6Spec {}
#[doc = "`write(|w| ..)` method takes [`dtx7_dtx6::W`](W) writer structure"]
impl crate::Writable for Dtx7Dtx6Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTX7_DTX6 to value 0"]
impl crate::Resettable for Dtx7Dtx6Spec {
    const RESET_VALUE: u32 = 0;
}
