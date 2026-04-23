#[doc = "Register `MCEDATOUT0_API` reader"]
pub type R = crate::R<Mcedatout0ApiSpec>;
#[doc = "Register `MCEDATOUT0_API` writer"]
pub type W = crate::W<Mcedatout0ApiSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pbecmd {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Pbecmd> for u8 {
    #[inline(always)]
    fn from(variant: Pbecmd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pbecmd {
    type Ux = u8;
}
impl crate::IsEnum for Pbecmd {}
#[doc = "Field `PBECMD` reader - Internal. Only to be used through TI provided API."]
pub type PbecmdR = crate::FieldReader<Pbecmd>;
impl PbecmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pbecmd> {
        match self.bits {
            31 => Some(Pbecmd::Allones),
            0 => Some(Pbecmd::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Pbecmd::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Pbecmd::Allzeros
    }
}
#[doc = "Field `PBECMD` writer - Internal. Only to be used through TI provided API."]
pub type PbecmdW<'a, REG> = crate::FieldWriter<'a, REG, 5, Pbecmd>;
impl<'a, REG> PbecmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Pbecmd::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Pbecmd::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u16 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u16;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            65535 => Some(Val::Allones),
            0 => Some(Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Val::Allzeros
    }
}
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbecmd(&self) -> PbecmdR {
        PbecmdR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbecmd(&mut self) -> PbecmdW<Mcedatout0ApiSpec> {
        PbecmdW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<Mcedatout0ApiSpec> {
        ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcedatout0_api::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcedatout0_api::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mcedatout0ApiSpec;
impl crate::RegisterSpec for Mcedatout0ApiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcedatout0_api::R`](R) reader structure"]
impl crate::Readable for Mcedatout0ApiSpec {}
#[doc = "`write(|w| ..)` method takes [`mcedatout0_api::W`](W) writer structure"]
impl crate::Writable for Mcedatout0ApiSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCEDATOUT0_API to value 0"]
impl crate::Resettable for Mcedatout0ApiSpec {
    const RESET_VALUE: u32 = 0;
}
