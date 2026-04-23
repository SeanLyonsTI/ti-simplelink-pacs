#[doc = "Register `RFECMDPAR1_RFECMDPAR0` reader"]
pub type R = crate::R<Rfecmdpar1Rfecmdpar0Spec>;
#[doc = "Register `RFECMDPAR1_RFECMDPAR0` writer"]
pub type W = crate::W<Rfecmdpar1Rfecmdpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Rfecmdpar0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Rfecmdpar0Val> for u16 {
    #[inline(always)]
    fn from(variant: Rfecmdpar0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rfecmdpar0Val {
    type Ux = u16;
}
impl crate::IsEnum for Rfecmdpar0Val {}
#[doc = "Field `RFECMDPAR0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Rfecmdpar0ValR = crate::FieldReader<Rfecmdpar0Val>;
impl Rfecmdpar0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rfecmdpar0Val> {
        match self.bits {
            65535 => Some(Rfecmdpar0Val::Allones),
            0 => Some(Rfecmdpar0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Rfecmdpar0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Rfecmdpar0Val::Allzeros
    }
}
#[doc = "Field `RFECMDPAR0_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Rfecmdpar0ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Rfecmdpar0Val>;
impl<'a, REG> Rfecmdpar0ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmdpar0Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmdpar0Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Rfecmdpar1Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Rfecmdpar1Val> for u16 {
    #[inline(always)]
    fn from(variant: Rfecmdpar1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rfecmdpar1Val {
    type Ux = u16;
}
impl crate::IsEnum for Rfecmdpar1Val {}
#[doc = "Field `RFECMDPAR1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Rfecmdpar1ValR = crate::FieldReader<Rfecmdpar1Val>;
impl Rfecmdpar1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rfecmdpar1Val> {
        match self.bits {
            65535 => Some(Rfecmdpar1Val::Allones),
            0 => Some(Rfecmdpar1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Rfecmdpar1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Rfecmdpar1Val::Allzeros
    }
}
#[doc = "Field `RFECMDPAR1_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Rfecmdpar1ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Rfecmdpar1Val>;
impl<'a, REG> Rfecmdpar1ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmdpar1Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmdpar1Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfecmdpar0_val(&self) -> Rfecmdpar0ValR {
        Rfecmdpar0ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfecmdpar1_val(&self) -> Rfecmdpar1ValR {
        Rfecmdpar1ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfecmdpar0_val(&mut self) -> Rfecmdpar0ValW<Rfecmdpar1Rfecmdpar0Spec> {
        Rfecmdpar0ValW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfecmdpar1_val(&mut self) -> Rfecmdpar1ValW<Rfecmdpar1Rfecmdpar0Spec> {
        Rfecmdpar1ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfecmdpar1_rfecmdpar0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfecmdpar1_rfecmdpar0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rfecmdpar1Rfecmdpar0Spec;
impl crate::RegisterSpec for Rfecmdpar1Rfecmdpar0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfecmdpar1_rfecmdpar0::R`](R) reader structure"]
impl crate::Readable for Rfecmdpar1Rfecmdpar0Spec {}
#[doc = "`write(|w| ..)` method takes [`rfecmdpar1_rfecmdpar0::W`](W) writer structure"]
impl crate::Writable for Rfecmdpar1Rfecmdpar0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RFECMDPAR1_RFECMDPAR0 to value 0"]
impl crate::Resettable for Rfecmdpar1Rfecmdpar0Spec {
    const RESET_VALUE: u32 = 0;
}
