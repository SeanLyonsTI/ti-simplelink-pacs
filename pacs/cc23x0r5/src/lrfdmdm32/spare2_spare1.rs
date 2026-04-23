#[doc = "Register `SPARE2_SPARE1` reader"]
pub type R = crate::R<Spare2Spare1Spec>;
#[doc = "Register `SPARE2_SPARE1` writer"]
pub type W = crate::W<Spare2Spare1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Spare1Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare1Val> for u16 {
    #[inline(always)]
    fn from(variant: Spare1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare1Val {
    type Ux = u16;
}
impl crate::IsEnum for Spare1Val {}
#[doc = "Field `SPARE1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Spare1ValR = crate::FieldReader<Spare1Val>;
impl Spare1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare1Val> {
        match self.bits {
            65535 => Some(Spare1Val::Allones),
            0 => Some(Spare1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare1Val::Allzeros
    }
}
#[doc = "Field `SPARE1_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Spare1ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Spare1Val>;
impl<'a, REG> Spare1ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare1Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare1Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Spare2Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare2Val> for u16 {
    #[inline(always)]
    fn from(variant: Spare2Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare2Val {
    type Ux = u16;
}
impl crate::IsEnum for Spare2Val {}
#[doc = "Field `SPARE2_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Spare2ValR = crate::FieldReader<Spare2Val>;
impl Spare2ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare2Val> {
        match self.bits {
            65535 => Some(Spare2Val::Allones),
            0 => Some(Spare2Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare2Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare2Val::Allzeros
    }
}
#[doc = "Field `SPARE2_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Spare2ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Spare2Val>;
impl<'a, REG> Spare2ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare2Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare2Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare1_val(&self) -> Spare1ValR {
        Spare1ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare2_val(&self) -> Spare2ValR {
        Spare2ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare1_val(&mut self) -> Spare1ValW<Spare2Spare1Spec> {
        Spare1ValW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare2_val(&mut self) -> Spare2ValW<Spare2Spare1Spec> {
        Spare2ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare2_spare1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare2_spare1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Spare2Spare1Spec;
impl crate::RegisterSpec for Spare2Spare1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`spare2_spare1::R`](R) reader structure"]
impl crate::Readable for Spare2Spare1Spec {}
#[doc = "`write(|w| ..)` method takes [`spare2_spare1::W`](W) writer structure"]
impl crate::Writable for Spare2Spare1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SPARE2_SPARE1 to value 0"]
impl crate::Resettable for Spare2Spare1Spec {
    const RESET_VALUE: u32 = 0;
}
