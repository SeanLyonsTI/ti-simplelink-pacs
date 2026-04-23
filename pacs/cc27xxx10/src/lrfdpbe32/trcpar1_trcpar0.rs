#[doc = "Register `TRCPAR1_TRCPAR0` reader"]
pub type R = crate::R<Trcpar1Trcpar0Spec>;
#[doc = "Register `TRCPAR1_TRCPAR0` writer"]
pub type W = crate::W<Trcpar1Trcpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Trcpar0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Trcpar0Val> for u16 {
    #[inline(always)]
    fn from(variant: Trcpar0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trcpar0Val {
    type Ux = u16;
}
impl crate::IsEnum for Trcpar0Val {}
#[doc = "Field `TRCPAR0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Trcpar0ValR = crate::FieldReader<Trcpar0Val>;
impl Trcpar0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trcpar0Val> {
        match self.bits {
            65535 => Some(Trcpar0Val::Allones),
            0 => Some(Trcpar0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Trcpar0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Trcpar0Val::Allzeros
    }
}
#[doc = "Field `TRCPAR0_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Trcpar0ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Trcpar0Val>;
impl<'a, REG> Trcpar0ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Trcpar0Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Trcpar0Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Trcpar1Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Trcpar1Val> for u16 {
    #[inline(always)]
    fn from(variant: Trcpar1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trcpar1Val {
    type Ux = u16;
}
impl crate::IsEnum for Trcpar1Val {}
#[doc = "Field `TRCPAR1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Trcpar1ValR = crate::FieldReader<Trcpar1Val>;
impl Trcpar1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trcpar1Val> {
        match self.bits {
            65535 => Some(Trcpar1Val::Allones),
            0 => Some(Trcpar1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Trcpar1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Trcpar1Val::Allzeros
    }
}
#[doc = "Field `TRCPAR1_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Trcpar1ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Trcpar1Val>;
impl<'a, REG> Trcpar1ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Trcpar1Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Trcpar1Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trcpar0_val(&self) -> Trcpar0ValR {
        Trcpar0ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trcpar1_val(&self) -> Trcpar1ValR {
        Trcpar1ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trcpar0_val(&mut self) -> Trcpar0ValW<Trcpar1Trcpar0Spec> {
        Trcpar0ValW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trcpar1_val(&mut self) -> Trcpar1ValW<Trcpar1Trcpar0Spec> {
        Trcpar1ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trcpar1_trcpar0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trcpar1_trcpar0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Trcpar1Trcpar0Spec;
impl crate::RegisterSpec for Trcpar1Trcpar0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trcpar1_trcpar0::R`](R) reader structure"]
impl crate::Readable for Trcpar1Trcpar0Spec {}
#[doc = "`write(|w| ..)` method takes [`trcpar1_trcpar0::W`](W) writer structure"]
impl crate::Writable for Trcpar1Trcpar0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TRCPAR1_TRCPAR0 to value 0"]
impl crate::Resettable for Trcpar1Trcpar0Spec {
    const RESET_VALUE: u32 = 0;
}
