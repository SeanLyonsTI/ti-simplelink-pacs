#[doc = "Register `RFEDATIN1_MDMCMDPAR2` reader"]
pub type R = crate::R<Rfedatin1Mdmcmdpar2Spec>;
#[doc = "Register `RFEDATIN1_MDMCMDPAR2` writer"]
pub type W = crate::W<Rfedatin1Mdmcmdpar2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Mdmcmdpar2Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Mdmcmdpar2Val> for u16 {
    #[inline(always)]
    fn from(variant: Mdmcmdpar2Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mdmcmdpar2Val {
    type Ux = u16;
}
impl crate::IsEnum for Mdmcmdpar2Val {}
#[doc = "Field `MDMCMDPAR2_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Mdmcmdpar2ValR = crate::FieldReader<Mdmcmdpar2Val>;
impl Mdmcmdpar2ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mdmcmdpar2Val> {
        match self.bits {
            65535 => Some(Mdmcmdpar2Val::Allones),
            0 => Some(Mdmcmdpar2Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Mdmcmdpar2Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Mdmcmdpar2Val::Allzeros
    }
}
#[doc = "Field `MDMCMDPAR2_VAL` writer - Internal. Only to be used through TI provided API."]
pub type Mdmcmdpar2ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Mdmcmdpar2Val>;
impl<'a, REG> Mdmcmdpar2ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmdpar2Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmdpar2Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Rfedatin1Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Rfedatin1Val> for u16 {
    #[inline(always)]
    fn from(variant: Rfedatin1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rfedatin1Val {
    type Ux = u16;
}
impl crate::IsEnum for Rfedatin1Val {}
#[doc = "Field `RFEDATIN1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Rfedatin1ValR = crate::FieldReader<Rfedatin1Val>;
impl Rfedatin1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rfedatin1Val> {
        match self.bits {
            65535 => Some(Rfedatin1Val::Allones),
            0 => Some(Rfedatin1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Rfedatin1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Rfedatin1Val::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmcmdpar2_val(&self) -> Mdmcmdpar2ValR {
        Mdmcmdpar2ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfedatin1_val(&self) -> Rfedatin1ValR {
        Rfedatin1ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmcmdpar2_val(&mut self) -> Mdmcmdpar2ValW<Rfedatin1Mdmcmdpar2Spec> {
        Mdmcmdpar2ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfedatin1_mdmcmdpar2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfedatin1_mdmcmdpar2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rfedatin1Mdmcmdpar2Spec;
impl crate::RegisterSpec for Rfedatin1Mdmcmdpar2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfedatin1_mdmcmdpar2::R`](R) reader structure"]
impl crate::Readable for Rfedatin1Mdmcmdpar2Spec {}
#[doc = "`write(|w| ..)` method takes [`rfedatin1_mdmcmdpar2::W`](W) writer structure"]
impl crate::Writable for Rfedatin1Mdmcmdpar2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RFEDATIN1_MDMCMDPAR2 to value 0"]
impl crate::Resettable for Rfedatin1Mdmcmdpar2Spec {
    const RESET_VALUE: u32 = 0;
}
