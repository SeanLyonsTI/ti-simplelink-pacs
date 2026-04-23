#[doc = "Register `VITBRMETRIC32_VITBRMETRIC10` reader"]
pub type R = crate::R<Vitbrmetric32Vitbrmetric10Spec>;
#[doc = "Register `VITBRMETRIC32_VITBRMETRIC10` writer"]
pub type W = crate::W<Vitbrmetric32Vitbrmetric10Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Met0 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Met0> for u8 {
    #[inline(always)]
    fn from(variant: Met0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Met0 {
    type Ux = u8;
}
impl crate::IsEnum for Met0 {}
#[doc = "Field `MET0` reader - Internal. Only to be used through TI provided API."]
pub type Met0R = crate::FieldReader<Met0>;
impl Met0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Met0> {
        match self.bits {
            255 => Some(Met0::Allones),
            0 => Some(Met0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Met0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Met0::Allzeros
    }
}
#[doc = "Field `MET0` writer - Internal. Only to be used through TI provided API."]
pub type Met0W<'a, REG> = crate::FieldWriter<'a, REG, 8, Met0>;
impl<'a, REG> Met0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Met0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Met0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Met1 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Met1> for u8 {
    #[inline(always)]
    fn from(variant: Met1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Met1 {
    type Ux = u8;
}
impl crate::IsEnum for Met1 {}
#[doc = "Field `MET1` reader - Internal. Only to be used through TI provided API."]
pub type Met1R = crate::FieldReader<Met1>;
impl Met1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Met1> {
        match self.bits {
            255 => Some(Met1::Allones),
            0 => Some(Met1::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Met1::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Met1::Allzeros
    }
}
#[doc = "Field `MET1` writer - Internal. Only to be used through TI provided API."]
pub type Met1W<'a, REG> = crate::FieldWriter<'a, REG, 8, Met1>;
impl<'a, REG> Met1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Met1::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Met1::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Met2 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Met2> for u8 {
    #[inline(always)]
    fn from(variant: Met2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Met2 {
    type Ux = u8;
}
impl crate::IsEnum for Met2 {}
#[doc = "Field `MET2` reader - Internal. Only to be used through TI provided API."]
pub type Met2R = crate::FieldReader<Met2>;
impl Met2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Met2> {
        match self.bits {
            255 => Some(Met2::Allones),
            0 => Some(Met2::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Met2::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Met2::Allzeros
    }
}
#[doc = "Field `MET2` writer - Internal. Only to be used through TI provided API."]
pub type Met2W<'a, REG> = crate::FieldWriter<'a, REG, 8, Met2>;
impl<'a, REG> Met2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Met2::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Met2::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Met3 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Met3> for u8 {
    #[inline(always)]
    fn from(variant: Met3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Met3 {
    type Ux = u8;
}
impl crate::IsEnum for Met3 {}
#[doc = "Field `MET3` reader - Internal. Only to be used through TI provided API."]
pub type Met3R = crate::FieldReader<Met3>;
impl Met3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Met3> {
        match self.bits {
            255 => Some(Met3::Allones),
            0 => Some(Met3::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Met3::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Met3::Allzeros
    }
}
#[doc = "Field `MET3` writer - Internal. Only to be used through TI provided API."]
pub type Met3W<'a, REG> = crate::FieldWriter<'a, REG, 8, Met3>;
impl<'a, REG> Met3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Met3::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Met3::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn met0(&self) -> Met0R {
        Met0R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn met1(&self) -> Met1R {
        Met1R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn met2(&self) -> Met2R {
        Met2R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn met3(&self) -> Met3R {
        Met3R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn met0(&mut self) -> Met0W<Vitbrmetric32Vitbrmetric10Spec> {
        Met0W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn met1(&mut self) -> Met1W<Vitbrmetric32Vitbrmetric10Spec> {
        Met1W::new(self, 8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn met2(&mut self) -> Met2W<Vitbrmetric32Vitbrmetric10Spec> {
        Met2W::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn met3(&mut self) -> Met3W<Vitbrmetric32Vitbrmetric10Spec> {
        Met3W::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitbrmetric32_vitbrmetric10::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitbrmetric32_vitbrmetric10::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Vitbrmetric32Vitbrmetric10Spec;
impl crate::RegisterSpec for Vitbrmetric32Vitbrmetric10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vitbrmetric32_vitbrmetric10::R`](R) reader structure"]
impl crate::Readable for Vitbrmetric32Vitbrmetric10Spec {}
#[doc = "`write(|w| ..)` method takes [`vitbrmetric32_vitbrmetric10::W`](W) writer structure"]
impl crate::Writable for Vitbrmetric32Vitbrmetric10Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets VITBRMETRIC32_VITBRMETRIC10 to value 0"]
impl crate::Resettable for Vitbrmetric32Vitbrmetric10Spec {
    const RESET_VALUE: u32 = 0;
}
