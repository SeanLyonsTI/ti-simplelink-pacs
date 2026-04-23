#[doc = "Register `DTX1_DTX0` reader"]
pub type R = crate::R<Dtx1Dtx0Spec>;
#[doc = "Register `DTX1_DTX0` writer"]
pub type W = crate::W<Dtx1Dtx0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp0 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp0> for u8 {
    #[inline(always)]
    fn from(variant: Shp0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp0 {
    type Ux = u8;
}
impl crate::IsEnum for Shp0 {}
#[doc = "Field `SHP0` reader - Internal. Only to be used through TI provided API."]
pub type Shp0R = crate::FieldReader<Shp0>;
impl Shp0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp0> {
        match self.bits {
            255 => Some(Shp0::Allones),
            0 => Some(Shp0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp0::Allzeros
    }
}
#[doc = "Field `SHP0` writer - Internal. Only to be used through TI provided API."]
pub type Shp0W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp0>;
impl<'a, REG> Shp0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp1 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp1> for u8 {
    #[inline(always)]
    fn from(variant: Shp1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp1 {
    type Ux = u8;
}
impl crate::IsEnum for Shp1 {}
#[doc = "Field `SHP1` reader - Internal. Only to be used through TI provided API."]
pub type Shp1R = crate::FieldReader<Shp1>;
impl Shp1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp1> {
        match self.bits {
            255 => Some(Shp1::Allones),
            0 => Some(Shp1::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp1::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp1::Allzeros
    }
}
#[doc = "Field `SHP1` writer - Internal. Only to be used through TI provided API."]
pub type Shp1W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp1>;
impl<'a, REG> Shp1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp1::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp1::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp2 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp2> for u8 {
    #[inline(always)]
    fn from(variant: Shp2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp2 {
    type Ux = u8;
}
impl crate::IsEnum for Shp2 {}
#[doc = "Field `SHP2` reader - Internal. Only to be used through TI provided API."]
pub type Shp2R = crate::FieldReader<Shp2>;
impl Shp2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp2> {
        match self.bits {
            255 => Some(Shp2::Allones),
            0 => Some(Shp2::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp2::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp2::Allzeros
    }
}
#[doc = "Field `SHP2` writer - Internal. Only to be used through TI provided API."]
pub type Shp2W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp2>;
impl<'a, REG> Shp2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp2::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp2::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp3 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp3> for u8 {
    #[inline(always)]
    fn from(variant: Shp3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp3 {
    type Ux = u8;
}
impl crate::IsEnum for Shp3 {}
#[doc = "Field `SHP3` reader - Internal. Only to be used through TI provided API."]
pub type Shp3R = crate::FieldReader<Shp3>;
impl Shp3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp3> {
        match self.bits {
            255 => Some(Shp3::Allones),
            0 => Some(Shp3::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp3::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp3::Allzeros
    }
}
#[doc = "Field `SHP3` writer - Internal. Only to be used through TI provided API."]
pub type Shp3W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp3>;
impl<'a, REG> Shp3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp3::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp3::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp0(&self) -> Shp0R {
        Shp0R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp1(&self) -> Shp1R {
        Shp1R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp2(&self) -> Shp2R {
        Shp2R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp3(&self) -> Shp3R {
        Shp3R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp0(&mut self) -> Shp0W<Dtx1Dtx0Spec> {
        Shp0W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp1(&mut self) -> Shp1W<Dtx1Dtx0Spec> {
        Shp1W::new(self, 8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp2(&mut self) -> Shp2W<Dtx1Dtx0Spec> {
        Shp2W::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp3(&mut self) -> Shp3W<Dtx1Dtx0Spec> {
        Shp3W::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx1_dtx0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx1_dtx0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtx1Dtx0Spec;
impl crate::RegisterSpec for Dtx1Dtx0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtx1_dtx0::R`](R) reader structure"]
impl crate::Readable for Dtx1Dtx0Spec {}
#[doc = "`write(|w| ..)` method takes [`dtx1_dtx0::W`](W) writer structure"]
impl crate::Writable for Dtx1Dtx0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTX1_DTX0 to value 0"]
impl crate::Resettable for Dtx1Dtx0Spec {
    const RESET_VALUE: u32 = 0;
}
