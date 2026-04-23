#[doc = "Register `DSCAPT2_DSCAPT1` reader"]
pub type R = crate::R<Dscapt2Dscapt1Spec>;
#[doc = "Register `DSCAPT2_DSCAPT1` writer"]
pub type W = crate::W<Dscapt2Dscapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dscapt1Val {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Dscapt1Val> for u8 {
    #[inline(always)]
    fn from(variant: Dscapt1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dscapt1Val {
    type Ux = u8;
}
impl crate::IsEnum for Dscapt1Val {}
#[doc = "Field `DSCAPT1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Dscapt1ValR = crate::FieldReader<Dscapt1Val>;
impl Dscapt1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dscapt1Val> {
        match self.bits {
            255 => Some(Dscapt1Val::Allones),
            0 => Some(Dscapt1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Dscapt1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Dscapt1Val::Allzeros
    }
}
#[doc = "Field `DSCAPT1_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Dscapt1ValW<'a, REG> = crate::FieldWriter<'a, REG, 8, Dscapt1Val>;
impl<'a, REG> Dscapt1ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Dscapt1Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Dscapt1Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dscapt2Val {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Dscapt2Val> for u8 {
    #[inline(always)]
    fn from(variant: Dscapt2Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dscapt2Val {
    type Ux = u8;
}
impl crate::IsEnum for Dscapt2Val {}
#[doc = "Field `DSCAPT2_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Dscapt2ValR = crate::FieldReader<Dscapt2Val>;
impl Dscapt2ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dscapt2Val> {
        match self.bits {
            255 => Some(Dscapt2Val::Allones),
            0 => Some(Dscapt2Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Dscapt2Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Dscapt2Val::Allzeros
    }
}
#[doc = "Field `DSCAPT2_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Dscapt2ValW<'a, REG> = crate::FieldWriter<'a, REG, 8, Dscapt2Val>;
impl<'a, REG> Dscapt2ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Dscapt2Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Dscapt2Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dscapt1_val(&self) -> Dscapt1ValR {
        Dscapt1ValR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dscapt2_val(&self) -> Dscapt2ValR {
        Dscapt2ValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dscapt1_val(&mut self) -> Dscapt1ValW<Dscapt2Dscapt1Spec> {
        Dscapt1ValW::new(self, 0)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dscapt2_val(&mut self) -> Dscapt2ValW<Dscapt2Dscapt1Spec> {
        Dscapt2ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dscapt2_dscapt1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dscapt2_dscapt1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dscapt2Dscapt1Spec;
impl crate::RegisterSpec for Dscapt2Dscapt1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dscapt2_dscapt1::R`](R) reader structure"]
impl crate::Readable for Dscapt2Dscapt1Spec {}
#[doc = "`write(|w| ..)` method takes [`dscapt2_dscapt1::W`](W) writer structure"]
impl crate::Writable for Dscapt2Dscapt1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DSCAPT2_DSCAPT1 to value 0"]
impl crate::Resettable for Dscapt2Dscapt1Spec {
    const RESET_VALUE: u32 = 0;
}
