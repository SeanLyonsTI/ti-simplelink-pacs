#[doc = "Register `DTX11_DTX10` reader"]
pub type R = crate::R<Dtx11Dtx10Spec>;
#[doc = "Register `DTX11_DTX10` writer"]
pub type W = crate::W<Dtx11Dtx10Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp20 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp20> for u8 {
    #[inline(always)]
    fn from(variant: Shp20) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp20 {
    type Ux = u8;
}
impl crate::IsEnum for Shp20 {}
#[doc = "Field `SHP20` reader - Internal. Only to be used through TI provided API."]
pub type Shp20R = crate::FieldReader<Shp20>;
impl Shp20R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp20> {
        match self.bits {
            255 => Some(Shp20::Allones),
            0 => Some(Shp20::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp20::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp20::Allzeros
    }
}
#[doc = "Field `SHP20` writer - Internal. Only to be used through TI provided API."]
pub type Shp20W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp20>;
impl<'a, REG> Shp20W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp20::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp20::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp21 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp21> for u8 {
    #[inline(always)]
    fn from(variant: Shp21) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp21 {
    type Ux = u8;
}
impl crate::IsEnum for Shp21 {}
#[doc = "Field `SHP21` reader - Internal. Only to be used through TI provided API."]
pub type Shp21R = crate::FieldReader<Shp21>;
impl Shp21R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp21> {
        match self.bits {
            255 => Some(Shp21::Allones),
            0 => Some(Shp21::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp21::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp21::Allzeros
    }
}
#[doc = "Field `SHP21` writer - Internal. Only to be used through TI provided API."]
pub type Shp21W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp21>;
impl<'a, REG> Shp21W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp21::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp21::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp22 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp22> for u8 {
    #[inline(always)]
    fn from(variant: Shp22) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp22 {
    type Ux = u8;
}
impl crate::IsEnum for Shp22 {}
#[doc = "Field `SHP22` reader - Internal. Only to be used through TI provided API."]
pub type Shp22R = crate::FieldReader<Shp22>;
impl Shp22R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp22> {
        match self.bits {
            255 => Some(Shp22::Allones),
            0 => Some(Shp22::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp22::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp22::Allzeros
    }
}
#[doc = "Field `SHP22` writer - Internal. Only to be used through TI provided API."]
pub type Shp22W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp22>;
impl<'a, REG> Shp22W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp22::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp22::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shp23 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Shp23> for u8 {
    #[inline(always)]
    fn from(variant: Shp23) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Shp23 {
    type Ux = u8;
}
impl crate::IsEnum for Shp23 {}
#[doc = "Field `SHP23` reader - Internal. Only to be used through TI provided API."]
pub type Shp23R = crate::FieldReader<Shp23>;
impl Shp23R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Shp23> {
        match self.bits {
            255 => Some(Shp23::Allones),
            0 => Some(Shp23::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Shp23::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Shp23::Allzeros
    }
}
#[doc = "Field `SHP23` writer - Internal. Only to be used through TI provided API."]
pub type Shp23W<'a, REG> = crate::FieldWriter<'a, REG, 8, Shp23>;
impl<'a, REG> Shp23W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Shp23::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Shp23::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp20(&self) -> Shp20R {
        Shp20R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp21(&self) -> Shp21R {
        Shp21R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp22(&self) -> Shp22R {
        Shp22R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn shp23(&self) -> Shp23R {
        Shp23R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp20(&mut self) -> Shp20W<Dtx11Dtx10Spec> {
        Shp20W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp21(&mut self) -> Shp21W<Dtx11Dtx10Spec> {
        Shp21W::new(self, 8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp22(&mut self) -> Shp22W<Dtx11Dtx10Spec> {
        Shp22W::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn shp23(&mut self) -> Shp23W<Dtx11Dtx10Spec> {
        Shp23W::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtx11_dtx10::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtx11_dtx10::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtx11Dtx10Spec;
impl crate::RegisterSpec for Dtx11Dtx10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtx11_dtx10::R`](R) reader structure"]
impl crate::Readable for Dtx11Dtx10Spec {}
#[doc = "`write(|w| ..)` method takes [`dtx11_dtx10::W`](W) writer structure"]
impl crate::Writable for Dtx11Dtx10Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTX11_DTX10 to value 0"]
impl crate::Resettable for Dtx11Dtx10Spec {
    const RESET_VALUE: u32 = 0;
}
