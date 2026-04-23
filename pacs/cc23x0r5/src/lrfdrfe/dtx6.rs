#[doc = "Register `DTX6` reader"]
pub type R = crate::R<Dtx6Spec>;
#[doc = "Register `DTX6` writer"]
pub type W = crate::W<Dtx6Spec>;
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
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp12(&mut self) -> Shp12W<Dtx6Spec> {
        Shp12W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp13(&mut self) -> Shp13W<Dtx6Spec> {
        Shp13W::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx6::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx6::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtx6Spec;
impl crate::RegisterSpec for Dtx6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtx6::R`](R) reader structure"]
impl crate::Readable for Dtx6Spec {}
#[doc = "`write(|w| ..)` method takes [`dtx6::W`](W) writer structure"]
impl crate::Writable for Dtx6Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTX6 to value 0"]
impl crate::Resettable for Dtx6Spec {
    const RESET_VALUE: u32 = 0;
}
