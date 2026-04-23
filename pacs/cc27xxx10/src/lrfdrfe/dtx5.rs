#[doc = "Register `DTX5` reader"]
pub type R = crate::R<Dtx5Spec>;
#[doc = "Register `DTX5` writer"]
pub type W = crate::W<Dtx5Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp10 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp10> for u8 {
    #[inline(always)]
    fn from(variant: Shp10) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp10 {
    type Ux = u8;
}
impl crate::IsEnum for Shp10 {}
#[doc = "Field `SHP10` reader - Internal. Only to be used through TI provided API."]
pub type Shp10R = crate::FieldReader<Shp10>;
impl Shp10R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp10> {
        match self.bits {
            255 => Some(Shp10::Allones),
            0 => Some(Shp10::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp10::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp10::Allzeros
    }
}
#[doc = "Field `SHP10` writer - Internal. Only to be used through TI provided API."]
pub type Shp10W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp10>;
impl<'a, REG> Shp10W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp10::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp10::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp11 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp11> for u8 {
    #[inline(always)]
    fn from(variant: Shp11) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp11 {
    type Ux = u8;
}
impl crate::IsEnum for Shp11 {}
#[doc = "Field `SHP11` reader - Internal. Only to be used through TI provided API."]
pub type Shp11R = crate::FieldReader<Shp11>;
impl Shp11R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp11> {
        match self.bits {
            255 => Some(Shp11::Allones),
            0 => Some(Shp11::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp11::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp11::Allzeros
    }
}
#[doc = "Field `SHP11` writer - Internal. Only to be used through TI provided API."]
pub type Shp11W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp11>;
impl<'a, REG> Shp11W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp11::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp11::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp10(&self) -> Shp10R {
        Shp10R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp11(&self) -> Shp11R {
        Shp11R::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp10(&mut self) -> Shp10W<Dtx5Spec> {
        Shp10W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp11(&mut self) -> Shp11W<Dtx5Spec> {
        Shp11W::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx5::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx5::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtx5Spec;
impl crate::RegisterSpec for Dtx5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtx5::R`](R) reader structure"]
impl crate::Readable for Dtx5Spec {}
#[doc = "`write(|w| ..)` method takes [`dtx5::W`](W) writer structure"]
impl crate::Writable for Dtx5Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTX5 to value 0"]
impl crate::Resettable for Dtx5Spec {
    const RESET_VALUE: u32 = 0;
}
