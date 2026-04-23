#[doc = "Register `DEMC1BEREF1_DEMC1BEREF0` reader"]
pub type R = crate::R<Demc1beref1Demc1beref0Spec>;
#[doc = "Register `DEMC1BEREF1_DEMC1BEREF0` writer"]
pub type W = crate::W<Demc1beref1Demc1beref0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Car15c0 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Car15c0> for u16 {
    #[inline(always)]
    fn from(variant: Car15c0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Car15c0 {
    type Ux = u16;
}
impl crate::IsEnum for Car15c0 {}
#[doc = "Field `CAR15C0` reader - Internal. Only to be used through TI provided API."]
pub type Car15c0R = crate::FieldReader<Car15c0>;
impl Car15c0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Car15c0> {
        match self.bits {
            65535 => Some(Car15c0::Allones),
            0 => Some(Car15c0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Car15c0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Car15c0::Allzeros
    }
}
#[doc = "Field `CAR15C0` writer - Internal. Only to be used through TI provided API."]
pub type Car15c0W<'a, REG> = crate::FieldWriter<'a, REG, 16, Car15c0>;
impl<'a, REG> Car15c0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Car15c0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Car15c0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Car31c16 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Car31c16> for u16 {
    #[inline(always)]
    fn from(variant: Car31c16) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Car31c16 {
    type Ux = u16;
}
impl crate::IsEnum for Car31c16 {}
#[doc = "Field `CAR31C16` reader - Internal. Only to be used through TI provided API."]
pub type Car31c16R = crate::FieldReader<Car31c16>;
impl Car31c16R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Car31c16> {
        match self.bits {
            65535 => Some(Car31c16::Allones),
            0 => Some(Car31c16::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Car31c16::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Car31c16::Allzeros
    }
}
#[doc = "Field `CAR31C16` writer - Internal. Only to be used through TI provided API."]
pub type Car31c16W<'a, REG> = crate::FieldWriter<'a, REG, 16, Car31c16>;
impl<'a, REG> Car31c16W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Car31c16::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Car31c16::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn car15c0(&self) -> Car15c0R {
        Car15c0R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn car31c16(&self) -> Car31c16R {
        Car31c16R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn car15c0(&mut self) -> Car15c0W<Demc1beref1Demc1beref0Spec> {
        Car15c0W::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn car31c16(&mut self) -> Car31c16W<Demc1beref1Demc1beref0Spec> {
        Car31c16W::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref1_demc1beref0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref1_demc1beref0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1beref1Demc1beref0Spec;
impl crate::RegisterSpec for Demc1beref1Demc1beref0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1beref1_demc1beref0::R`](R) reader structure"]
impl crate::Readable for Demc1beref1Demc1beref0Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1beref1_demc1beref0::W`](W) writer structure"]
impl crate::Writable for Demc1beref1Demc1beref0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMC1BEREF1_DEMC1BEREF0 to value 0"]
impl crate::Resettable for Demc1beref1Demc1beref0Spec {
    const RESET_VALUE: u32 = 0;
}
