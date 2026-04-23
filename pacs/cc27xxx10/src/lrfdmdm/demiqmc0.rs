#[doc = "Register `DEMIQMC0` reader"]
pub type R = crate::R<Demiqmc0Spec>;
#[doc = "Register `DEMIQMC0` writer"]
pub type W = crate::W<Demiqmc0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phasefactor {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Phasefactor> for u8 {
    #[inline(always)]
    fn from(variant: Phasefactor) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Phasefactor {
    type Ux = u8;
}
impl crate::IsEnum for Phasefactor {}
#[doc = "Field `PHASEFACTOR` reader - Internal. Only to be used through TI provided API."]
pub type PhasefactorR = crate::FieldReader<Phasefactor>;
impl PhasefactorR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Phasefactor> {
        match self.bits {
            255 => Some(Phasefactor::Allones),
            0 => Some(Phasefactor::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Phasefactor::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Phasefactor::Allzeros
    }
}
#[doc = "Field `PHASEFACTOR` writer - Internal. Only to be used through TI provided API."]
pub type PhasefactorW<'a, REG> = crate::FieldWriter<'a, REG, 8, Phasefactor>;
impl<'a, REG> PhasefactorW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Phasefactor::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Phasefactor::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gainfactor {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Gainfactor> for u8 {
    #[inline(always)]
    fn from(variant: Gainfactor) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Gainfactor {
    type Ux = u8;
}
impl crate::IsEnum for Gainfactor {}
#[doc = "Field `GAINFACTOR` reader - Internal. Only to be used through TI provided API."]
pub type GainfactorR = crate::FieldReader<Gainfactor>;
impl GainfactorR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Gainfactor> {
        match self.bits {
            255 => Some(Gainfactor::Allones),
            0 => Some(Gainfactor::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Gainfactor::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Gainfactor::Allzeros
    }
}
#[doc = "Field `GAINFACTOR` writer - Internal. Only to be used through TI provided API."]
pub type GainfactorW<'a, REG> = crate::FieldWriter<'a, REG, 8, Gainfactor>;
impl<'a, REG> GainfactorW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Gainfactor::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Gainfactor::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phasefactor(&self) -> PhasefactorR {
        PhasefactorR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gainfactor(&self) -> GainfactorR {
        GainfactorR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phasefactor(&mut self) -> PhasefactorW<Demiqmc0Spec> {
        PhasefactorW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gainfactor(&mut self) -> GainfactorW<Demiqmc0Spec> {
        GainfactorW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demiqmc0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demiqmc0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demiqmc0Spec;
impl crate::RegisterSpec for Demiqmc0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demiqmc0::R`](R) reader structure"]
impl crate::Readable for Demiqmc0Spec {}
#[doc = "`write(|w| ..)` method takes [`demiqmc0::W`](W) writer structure"]
impl crate::Writable for Demiqmc0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMIQMC0 to value 0"]
impl crate::Resettable for Demiqmc0Spec {
    const RESET_VALUE: u32 = 0;
}
