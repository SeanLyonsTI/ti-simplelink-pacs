#[doc = "Register `PBEDATOUT0_PBEDATOUT1` reader"]
pub type R = crate::R<Pbedatout0Pbedatout1Spec>;
#[doc = "Register `PBEDATOUT0_PBEDATOUT1` writer"]
pub type W = crate::W<Pbedatout0Pbedatout1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Pbedatout1Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Pbedatout1Val> for u16 {
    #[inline(always)]
    fn from(variant: Pbedatout1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pbedatout1Val {
    type Ux = u16;
}
impl crate::IsEnum for Pbedatout1Val {}
#[doc = "Field `PBEDATOUT1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Pbedatout1ValR = crate::FieldReader<Pbedatout1Val>;
impl Pbedatout1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pbedatout1Val> {
        match self.bits {
            65535 => Some(Pbedatout1Val::Allones),
            0 => Some(Pbedatout1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Pbedatout1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Pbedatout1Val::Allzeros
    }
}
#[doc = "Field `PBEDATOUT1_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Pbedatout1ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Pbedatout1Val>;
impl<'a, REG> Pbedatout1ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Pbedatout1Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Pbedatout1Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Pbedatout0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Pbedatout0Val> for u16 {
    #[inline(always)]
    fn from(variant: Pbedatout0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pbedatout0Val {
    type Ux = u16;
}
impl crate::IsEnum for Pbedatout0Val {}
#[doc = "Field `PBEDATOUT0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Pbedatout0ValR = crate::FieldReader<Pbedatout0Val>;
impl Pbedatout0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pbedatout0Val> {
        match self.bits {
            65535 => Some(Pbedatout0Val::Allones),
            0 => Some(Pbedatout0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Pbedatout0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Pbedatout0Val::Allzeros
    }
}
#[doc = "Field `PBEDATOUT0_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Pbedatout0ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Pbedatout0Val>;
impl<'a, REG> Pbedatout0ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Pbedatout0Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Pbedatout0Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbedatout1_val(&self) -> Pbedatout1ValR {
        Pbedatout1ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbedatout0_val(&self) -> Pbedatout0ValR {
        Pbedatout0ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbedatout1_val(&mut self) -> Pbedatout1ValW<Pbedatout0Pbedatout1Spec> {
        Pbedatout1ValW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbedatout0_val(&mut self) -> Pbedatout0ValW<Pbedatout0Pbedatout1Spec> {
        Pbedatout0ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbedatout0_pbedatout1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbedatout0_pbedatout1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pbedatout0Pbedatout1Spec;
impl crate::RegisterSpec for Pbedatout0Pbedatout1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pbedatout0_pbedatout1::R`](R) reader structure"]
impl crate::Readable for Pbedatout0Pbedatout1Spec {}
#[doc = "`write(|w| ..)` method takes [`pbedatout0_pbedatout1::W`](W) writer structure"]
impl crate::Writable for Pbedatout0Pbedatout1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PBEDATOUT0_PBEDATOUT1 to value 0"]
impl crate::Resettable for Pbedatout0Pbedatout1Spec {
    const RESET_VALUE: u32 = 0;
}
