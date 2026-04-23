#[doc = "Register `SPARE3_SPARE2` reader"]
pub type R = crate::R<Spare3Spare2Spec>;
#[doc = "Register `SPARE3_SPARE2` writer"]
pub type W = crate::W<Spare3Spare2Spec>;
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
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Spare3Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare3Val> for u16 {
    #[inline(always)]
    fn from(variant: Spare3Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare3Val {
    type Ux = u16;
}
impl crate::IsEnum for Spare3Val {}
#[doc = "Field `SPARE3_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Spare3ValR = crate::FieldReader<Spare3Val>;
impl Spare3ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare3Val> {
        match self.bits {
            65535 => Some(Spare3Val::Allones),
            0 => Some(Spare3Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare3Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare3Val::Allzeros
    }
}
#[doc = "Field `SPARE3_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Spare3ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Spare3Val>;
impl<'a, REG> Spare3ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare3Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare3Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare2_val(&self) -> Spare2ValR {
        Spare2ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare3_val(&self) -> Spare3ValR {
        Spare3ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare2_val(&mut self) -> Spare2ValW<Spare3Spare2Spec> {
        Spare2ValW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare3_val(&mut self) -> Spare3ValW<Spare3Spare2Spec> {
        Spare3ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare3_spare2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare3_spare2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Spare3Spare2Spec;
impl crate::RegisterSpec for Spare3Spare2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`spare3_spare2::R`](R) reader structure"]
impl crate::Readable for Spare3Spare2Spec {}
#[doc = "`write(|w| ..)` method takes [`spare3_spare2::W`](W) writer structure"]
impl crate::Writable for Spare3Spare2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SPARE3_SPARE2 to value 0"]
impl crate::Resettable for Spare3Spare2Spec {
    const RESET_VALUE: u32 = 0;
}
