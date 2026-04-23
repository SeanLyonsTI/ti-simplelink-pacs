#[doc = "Register `PRE0` reader"]
pub type R = crate::R<Pre0Spec>;
#[doc = "Register `PRE0` writer"]
pub type W = crate::W<Pre0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Plldiv0 {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Plldiv0> for u8 {
    #[inline(always)]
    fn from(variant: Plldiv0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Plldiv0 {
    type Ux = u8;
}
impl crate::IsEnum for Plldiv0 {}
#[doc = "Field `PLLDIV0` reader - Internal. Only to be used through TI provided API."]
pub type Plldiv0R = crate::FieldReader<Plldiv0>;
impl Plldiv0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Plldiv0> {
        match self.bits {
            63 => Some(Plldiv0::Allones),
            0 => Some(Plldiv0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Plldiv0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Plldiv0::Allzeros
    }
}
#[doc = "Field `PLLDIV0` writer - Internal. Only to be used through TI provided API."]
pub type Plldiv0W<'a, REG> = crate::FieldWriter<'a, REG, 6, Plldiv0>;
impl<'a, REG> Plldiv0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Plldiv0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Plldiv0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare6 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Allones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare6> for u8 {
    #[inline(always)]
    fn from(variant: Spare6) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare6 {
    type Ux = u8;
}
impl crate::IsEnum for Spare6 {}
#[doc = "Field `SPARE6` reader - Internal. Only to be used through TI provided API."]
pub type Spare6R = crate::FieldReader<Spare6>;
impl Spare6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare6> {
        match self.bits {
            3 => Some(Spare6::Allones),
            0 => Some(Spare6::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare6::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare6::Allzeros
    }
}
#[doc = "Field `SPARE6` writer - Internal. Only to be used through TI provided API."]
pub type Spare6W<'a, REG> = crate::FieldWriter<'a, REG, 2, Spare6>;
impl<'a, REG> Spare6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare6::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare6::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Plldiv1 {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Plldiv1> for u8 {
    #[inline(always)]
    fn from(variant: Plldiv1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Plldiv1 {
    type Ux = u8;
}
impl crate::IsEnum for Plldiv1 {}
#[doc = "Field `PLLDIV1` reader - Internal. Only to be used through TI provided API."]
pub type Plldiv1R = crate::FieldReader<Plldiv1>;
impl Plldiv1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Plldiv1> {
        match self.bits {
            63 => Some(Plldiv1::Allones),
            0 => Some(Plldiv1::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Plldiv1::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Plldiv1::Allzeros
    }
}
#[doc = "Field `PLLDIV1` writer - Internal. Only to be used through TI provided API."]
pub type Plldiv1W<'a, REG> = crate::FieldWriter<'a, REG, 6, Plldiv1>;
impl<'a, REG> Plldiv1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Plldiv1::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Plldiv1::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare14 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Allones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare14> for u8 {
    #[inline(always)]
    fn from(variant: Spare14) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare14 {
    type Ux = u8;
}
impl crate::IsEnum for Spare14 {}
#[doc = "Field `SPARE14` reader - Internal. Only to be used through TI provided API."]
pub type Spare14R = crate::FieldReader<Spare14>;
impl Spare14R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare14> {
        match self.bits {
            3 => Some(Spare14::Allones),
            0 => Some(Spare14::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare14::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare14::Allzeros
    }
}
#[doc = "Field `SPARE14` writer - Internal. Only to be used through TI provided API."]
pub type Spare14W<'a, REG> = crate::FieldWriter<'a, REG, 2, Spare14>;
impl<'a, REG> Spare14W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare14::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare14::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn plldiv0(&self) -> Plldiv0R {
        Plldiv0R::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare6(&self) -> Spare6R {
        Spare6R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn plldiv1(&self) -> Plldiv1R {
        Plldiv1R::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare14(&self) -> Spare14R {
        Spare14R::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn plldiv0(&mut self) -> Plldiv0W<Pre0Spec> {
        Plldiv0W::new(self, 0)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare6(&mut self) -> Spare6W<Pre0Spec> {
        Spare6W::new(self, 6)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn plldiv1(&mut self) -> Plldiv1W<Pre0Spec> {
        Plldiv1W::new(self, 8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare14(&mut self) -> Spare14W<Pre0Spec> {
        Spare14W::new(self, 14)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pre0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pre0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pre0Spec;
impl crate::RegisterSpec for Pre0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pre0::R`](R) reader structure"]
impl crate::Readable for Pre0Spec {}
#[doc = "`write(|w| ..)` method takes [`pre0::W`](W) writer structure"]
impl crate::Writable for Pre0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PRE0 to value 0"]
impl crate::Resettable for Pre0Spec {
    const RESET_VALUE: u32 = 0;
}
