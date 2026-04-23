#[doc = "Register `SPARE5_SPARE4` reader"]
pub type R = crate::R<Spare5Spare4Spec>;
#[doc = "Register `SPARE5_SPARE4` writer"]
pub type W = crate::W<Spare5Spare4Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Spare4Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare4Val> for u16 {
    #[inline(always)]
    fn from(variant: Spare4Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare4Val {
    type Ux = u16;
}
impl crate::IsEnum for Spare4Val {}
#[doc = "Field `SPARE4_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Spare4ValR = crate::FieldReader<Spare4Val>;
impl Spare4ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare4Val> {
        match self.bits {
            65535 => Some(Spare4Val::Allones),
            0 => Some(Spare4Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare4Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare4Val::Allzeros
    }
}
#[doc = "Field `SPARE4_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Spare4ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Spare4Val>;
impl<'a, REG> Spare4ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare4Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare4Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Spare5Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare5Val> for u16 {
    #[inline(always)]
    fn from(variant: Spare5Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare5Val {
    type Ux = u16;
}
impl crate::IsEnum for Spare5Val {}
#[doc = "Field `SPARE5_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Spare5ValR = crate::FieldReader<Spare5Val>;
impl Spare5ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare5Val> {
        match self.bits {
            65535 => Some(Spare5Val::Allones),
            0 => Some(Spare5Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare5Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare5Val::Allzeros
    }
}
#[doc = "Field `SPARE5_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Spare5ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Spare5Val>;
impl<'a, REG> Spare5ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare5Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare5Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare4_val(&self) -> Spare4ValR {
        Spare4ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare5_val(&self) -> Spare5ValR {
        Spare5ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare4_val(&mut self) -> Spare4ValW<Spare5Spare4Spec> {
        Spare4ValW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare5_val(&mut self) -> Spare5ValW<Spare5Spare4Spec> {
        Spare5ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare5_spare4::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare5_spare4::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Spare5Spare4Spec;
impl crate::RegisterSpec for Spare5Spare4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`spare5_spare4::R`](R) reader structure"]
impl crate::Readable for Spare5Spare4Spec {}
#[doc = "`write(|w| ..)` method takes [`spare5_spare4::W`](W) writer structure"]
impl crate::Writable for Spare5Spare4Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SPARE5_SPARE4 to value 0"]
impl crate::Resettable for Spare5Spare4Spec {
    const RESET_VALUE: u32 = 0;
}
