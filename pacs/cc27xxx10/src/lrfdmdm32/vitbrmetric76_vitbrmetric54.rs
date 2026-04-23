#[doc = "Register `VITBRMETRIC76_VITBRMETRIC54` reader"]
pub type R = crate::R<Vitbrmetric76Vitbrmetric54Spec>;
#[doc = "Register `VITBRMETRIC76_VITBRMETRIC54` writer"]
pub type W = crate::W<Vitbrmetric76Vitbrmetric54Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Met4 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Met4> for u8 {
    #[inline(always)]
    fn from(variant: Met4) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Met4 {
    type Ux = u8;
}
impl crate::IsEnum for Met4 {}
#[doc = "Field `MET4` reader - Internal. Only to be used through TI provided API."]
pub type Met4R = crate::FieldReader<Met4>;
impl Met4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Met4> {
        match self.bits {
            255 => Some(Met4::Allones),
            0 => Some(Met4::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Met4::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Met4::Allzeros
    }
}
#[doc = "Field `MET4` writer - Internal. Only to be used through TI provided API."]
pub type Met4W<'a, REG> = crate::FieldWriter<'a, REG, 8, Met4>;
impl<'a, REG> Met4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Met4::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Met4::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Met5 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Met5> for u8 {
    #[inline(always)]
    fn from(variant: Met5) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Met5 {
    type Ux = u8;
}
impl crate::IsEnum for Met5 {}
#[doc = "Field `MET5` reader - Internal. Only to be used through TI provided API."]
pub type Met5R = crate::FieldReader<Met5>;
impl Met5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Met5> {
        match self.bits {
            255 => Some(Met5::Allones),
            0 => Some(Met5::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Met5::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Met5::Allzeros
    }
}
#[doc = "Field `MET5` writer - Internal. Only to be used through TI provided API."]
pub type Met5W<'a, REG> = crate::FieldWriter<'a, REG, 8, Met5>;
impl<'a, REG> Met5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Met5::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Met5::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Met6 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Met6> for u8 {
    #[inline(always)]
    fn from(variant: Met6) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Met6 {
    type Ux = u8;
}
impl crate::IsEnum for Met6 {}
#[doc = "Field `MET6` reader - Internal. Only to be used through TI provided API."]
pub type Met6R = crate::FieldReader<Met6>;
impl Met6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Met6> {
        match self.bits {
            255 => Some(Met6::Allones),
            0 => Some(Met6::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Met6::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Met6::Allzeros
    }
}
#[doc = "Field `MET6` writer - Internal. Only to be used through TI provided API."]
pub type Met6W<'a, REG> = crate::FieldWriter<'a, REG, 8, Met6>;
impl<'a, REG> Met6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Met6::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Met6::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Met7 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Met7> for u8 {
    #[inline(always)]
    fn from(variant: Met7) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Met7 {
    type Ux = u8;
}
impl crate::IsEnum for Met7 {}
#[doc = "Field `MET7` reader - Internal. Only to be used through TI provided API."]
pub type Met7R = crate::FieldReader<Met7>;
impl Met7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Met7> {
        match self.bits {
            255 => Some(Met7::Allones),
            0 => Some(Met7::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Met7::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Met7::Allzeros
    }
}
#[doc = "Field `MET7` writer - Internal. Only to be used through TI provided API."]
pub type Met7W<'a, REG> = crate::FieldWriter<'a, REG, 8, Met7>;
impl<'a, REG> Met7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Met7::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Met7::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn met4(&self) -> Met4R {
        Met4R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn met5(&self) -> Met5R {
        Met5R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn met6(&self) -> Met6R {
        Met6R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn met7(&self) -> Met7R {
        Met7R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn met4(&mut self) -> Met4W<Vitbrmetric76Vitbrmetric54Spec> {
        Met4W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn met5(&mut self) -> Met5W<Vitbrmetric76Vitbrmetric54Spec> {
        Met5W::new(self, 8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn met6(&mut self) -> Met6W<Vitbrmetric76Vitbrmetric54Spec> {
        Met6W::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn met7(&mut self) -> Met7W<Vitbrmetric76Vitbrmetric54Spec> {
        Met7W::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitbrmetric76_vitbrmetric54::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitbrmetric76_vitbrmetric54::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Vitbrmetric76Vitbrmetric54Spec;
impl crate::RegisterSpec for Vitbrmetric76Vitbrmetric54Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vitbrmetric76_vitbrmetric54::R`](R) reader structure"]
impl crate::Readable for Vitbrmetric76Vitbrmetric54Spec {}
#[doc = "`write(|w| ..)` method takes [`vitbrmetric76_vitbrmetric54::W`](W) writer structure"]
impl crate::Writable for Vitbrmetric76Vitbrmetric54Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets VITBRMETRIC76_VITBRMETRIC54 to value 0"]
impl crate::Resettable for Vitbrmetric76Vitbrmetric54Spec {
    const RESET_VALUE: u32 = 0;
}
