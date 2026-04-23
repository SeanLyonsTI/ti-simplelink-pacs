#[doc = "Register `DSCAPT0_FECAPT1` reader"]
pub type R = crate::R<Dscapt0Fecapt1Spec>;
#[doc = "Register `DSCAPT0_FECAPT1` writer"]
pub type W = crate::W<Dscapt0Fecapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Fecapt1Val {
    #[doc = "8191: Internal. Only to be used through TI provided API."]
    Allones = 8191,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Fecapt1Val> for u16 {
    #[inline(always)]
    fn from(variant: Fecapt1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Fecapt1Val {
    type Ux = u16;
}
impl crate::IsEnum for Fecapt1Val {}
#[doc = "Field `FECAPT1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Fecapt1ValR = crate::FieldReader<Fecapt1Val>;
impl Fecapt1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Fecapt1Val> {
        match self.bits {
            8191 => Some(Fecapt1Val::Allones),
            0 => Some(Fecapt1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Fecapt1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Fecapt1Val::Allzeros
    }
}
#[doc = "Field `FECAPT1_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Fecapt1ValW<'a, REG> = crate::FieldWriter<'a, REG, 13, Fecapt1Val>;
impl<'a, REG> Fecapt1ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Fecapt1Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Fecapt1Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dscapt0Val {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Dscapt0Val> for u8 {
    #[inline(always)]
    fn from(variant: Dscapt0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dscapt0Val {
    type Ux = u8;
}
impl crate::IsEnum for Dscapt0Val {}
#[doc = "Field `DSCAPT0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Dscapt0ValR = crate::FieldReader<Dscapt0Val>;
impl Dscapt0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dscapt0Val> {
        match self.bits {
            255 => Some(Dscapt0Val::Allones),
            0 => Some(Dscapt0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Dscapt0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Dscapt0Val::Allzeros
    }
}
#[doc = "Field `DSCAPT0_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Dscapt0ValW<'a, REG> = crate::FieldWriter<'a, REG, 8, Dscapt0Val>;
impl<'a, REG> Dscapt0ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Dscapt0Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Dscapt0Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fecapt1_val(&self) -> Fecapt1ValR {
        Fecapt1ValR::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dscapt0_val(&self) -> Dscapt0ValR {
        Dscapt0ValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fecapt1_val(&mut self) -> Fecapt1ValW<Dscapt0Fecapt1Spec> {
        Fecapt1ValW::new(self, 0)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dscapt0_val(&mut self) -> Dscapt0ValW<Dscapt0Fecapt1Spec> {
        Dscapt0ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dscapt0_fecapt1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dscapt0_fecapt1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dscapt0Fecapt1Spec;
impl crate::RegisterSpec for Dscapt0Fecapt1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dscapt0_fecapt1::R`](R) reader structure"]
impl crate::Readable for Dscapt0Fecapt1Spec {}
#[doc = "`write(|w| ..)` method takes [`dscapt0_fecapt1::W`](W) writer structure"]
impl crate::Writable for Dscapt0Fecapt1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DSCAPT0_FECAPT1 to value 0"]
impl crate::Resettable for Dscapt0Fecapt1Spec {
    const RESET_VALUE: u32 = 0;
}
