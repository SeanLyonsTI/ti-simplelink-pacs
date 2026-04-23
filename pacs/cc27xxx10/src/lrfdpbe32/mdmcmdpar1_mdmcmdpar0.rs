#[doc = "Register `MDMCMDPAR1_MDMCMDPAR0` reader"]
pub type R = crate::R<Mdmcmdpar1Mdmcmdpar0Spec>;
#[doc = "Register `MDMCMDPAR1_MDMCMDPAR0` writer"]
pub type W = crate::W<Mdmcmdpar1Mdmcmdpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Mdmcmdpar0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Mdmcmdpar0Val> for u16 {
    #[inline(always)]
    fn from(variant: Mdmcmdpar0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mdmcmdpar0Val {
    type Ux = u16;
}
impl crate::IsEnum for Mdmcmdpar0Val {}
#[doc = "Field `MDMCMDPAR0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Mdmcmdpar0ValR = crate::FieldReader<Mdmcmdpar0Val>;
impl Mdmcmdpar0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mdmcmdpar0Val> {
        match self.bits {
            65535 => Some(Mdmcmdpar0Val::Allones),
            0 => Some(Mdmcmdpar0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Mdmcmdpar0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Mdmcmdpar0Val::Allzeros
    }
}
#[doc = "Field `MDMCMDPAR0_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Mdmcmdpar0ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Mdmcmdpar0Val>;
impl<'a, REG> Mdmcmdpar0ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmdpar0Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmdpar0Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Mdmcmdpar1Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Mdmcmdpar1Val> for u16 {
    #[inline(always)]
    fn from(variant: Mdmcmdpar1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mdmcmdpar1Val {
    type Ux = u16;
}
impl crate::IsEnum for Mdmcmdpar1Val {}
#[doc = "Field `MDMCMDPAR1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Mdmcmdpar1ValR = crate::FieldReader<Mdmcmdpar1Val>;
impl Mdmcmdpar1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mdmcmdpar1Val> {
        match self.bits {
            65535 => Some(Mdmcmdpar1Val::Allones),
            0 => Some(Mdmcmdpar1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Mdmcmdpar1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Mdmcmdpar1Val::Allzeros
    }
}
#[doc = "Field `MDMCMDPAR1_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Mdmcmdpar1ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Mdmcmdpar1Val>;
impl<'a, REG> Mdmcmdpar1ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmdpar1Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmdpar1Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmcmdpar0_val(&self) -> Mdmcmdpar0ValR {
        Mdmcmdpar0ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmcmdpar1_val(&self) -> Mdmcmdpar1ValR {
        Mdmcmdpar1ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmcmdpar0_val(&mut self) -> Mdmcmdpar0ValW<Mdmcmdpar1Mdmcmdpar0Spec> {
        Mdmcmdpar0ValW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmcmdpar1_val(&mut self) -> Mdmcmdpar1ValW<Mdmcmdpar1Mdmcmdpar0Spec> {
        Mdmcmdpar1ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmcmdpar1_mdmcmdpar0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmcmdpar1_mdmcmdpar0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mdmcmdpar1Mdmcmdpar0Spec;
impl crate::RegisterSpec for Mdmcmdpar1Mdmcmdpar0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmcmdpar1_mdmcmdpar0::R`](R) reader structure"]
impl crate::Readable for Mdmcmdpar1Mdmcmdpar0Spec {}
#[doc = "`write(|w| ..)` method takes [`mdmcmdpar1_mdmcmdpar0::W`](W) writer structure"]
impl crate::Writable for Mdmcmdpar1Mdmcmdpar0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMCMDPAR1_MDMCMDPAR0 to value 0"]
impl crate::Resettable for Mdmcmdpar1Mdmcmdpar0Spec {
    const RESET_VALUE: u32 = 0;
}
