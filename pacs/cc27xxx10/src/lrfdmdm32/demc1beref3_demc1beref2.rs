#[doc = "Register `DEMC1BEREF3_DEMC1BEREF2` reader"]
pub type R = crate::R<Demc1beref3Demc1beref2Spec>;
#[doc = "Register `DEMC1BEREF3_DEMC1BEREF2` writer"]
pub type W = crate::W<Demc1beref3Demc1beref2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Cbr15c0 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cbr15c0> for u16 {
    #[inline(always)]
    fn from(variant: Cbr15c0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cbr15c0 {
    type Ux = u16;
}
impl crate::IsEnum for Cbr15c0 {}
#[doc = "Field `CBR15C0` reader - Internal. Only to be used through TI provided API."]
pub type Cbr15c0R = crate::FieldReader<Cbr15c0>;
impl Cbr15c0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cbr15c0> {
        match self.bits {
            65535 => Some(Cbr15c0::Allones),
            0 => Some(Cbr15c0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cbr15c0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cbr15c0::Allzeros
    }
}
#[doc = "Field `CBR15C0` writer - Internal. Only to be used through TI provided API."]
pub type Cbr15c0W<'a, REG> = crate::FieldWriter<'a, REG, 16, Cbr15c0>;
impl<'a, REG> Cbr15c0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cbr15c0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cbr15c0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Cbr31c16 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cbr31c16> for u16 {
    #[inline(always)]
    fn from(variant: Cbr31c16) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cbr31c16 {
    type Ux = u16;
}
impl crate::IsEnum for Cbr31c16 {}
#[doc = "Field `CBR31C16` reader - Internal. Only to be used through TI provided API."]
pub type Cbr31c16R = crate::FieldReader<Cbr31c16>;
impl Cbr31c16R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cbr31c16> {
        match self.bits {
            65535 => Some(Cbr31c16::Allones),
            0 => Some(Cbr31c16::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cbr31c16::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cbr31c16::Allzeros
    }
}
#[doc = "Field `CBR31C16` writer - Internal. Only to be used through TI provided API."]
pub type Cbr31c16W<'a, REG> = crate::FieldWriter<'a, REG, 16, Cbr31c16>;
impl<'a, REG> Cbr31c16W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cbr31c16::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cbr31c16::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cbr15c0(&self) -> Cbr15c0R {
        Cbr15c0R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cbr31c16(&self) -> Cbr31c16R {
        Cbr31c16R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cbr15c0(&mut self) -> Cbr15c0W<Demc1beref3Demc1beref2Spec> {
        Cbr15c0W::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cbr31c16(&mut self) -> Cbr31c16W<Demc1beref3Demc1beref2Spec> {
        Cbr31c16W::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demc1beref3_demc1beref2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demc1beref3_demc1beref2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1beref3Demc1beref2Spec;
impl crate::RegisterSpec for Demc1beref3Demc1beref2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1beref3_demc1beref2::R`](R) reader structure"]
impl crate::Readable for Demc1beref3Demc1beref2Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1beref3_demc1beref2::W`](W) writer structure"]
impl crate::Writable for Demc1beref3Demc1beref2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMC1BEREF3_DEMC1BEREF2 to value 0"]
impl crate::Resettable for Demc1beref3Demc1beref2Spec {
    const RESET_VALUE: u32 = 0;
}
