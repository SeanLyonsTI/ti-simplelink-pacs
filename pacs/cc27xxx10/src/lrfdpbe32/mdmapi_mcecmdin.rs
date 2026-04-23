#[doc = "Register `MDMAPI_MCECMDIN` reader"]
pub type R = crate::R<MdmapiMcecmdinSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Val {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u8 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u8;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            15 => Some(Val::Allones),
            0 => Some(Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Val::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mdmcmd {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Mdmcmd> for u8 {
    #[inline(always)]
    fn from(variant: Mdmcmd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mdmcmd {
    type Ux = u8;
}
impl crate::IsEnum for Mdmcmd {}
#[doc = "Field `MDMCMD` reader - Internal. Only to be used through TI provided API."]
pub type MdmcmdR = crate::FieldReader<Mdmcmd>;
impl MdmcmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mdmcmd> {
        match self.bits {
            15 => Some(Mdmcmd::Allones),
            0 => Some(Mdmcmd::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Mdmcmd::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Mdmcmd::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Protocolid {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Protocolid> for u8 {
    #[inline(always)]
    fn from(variant: Protocolid) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Protocolid {
    type Ux = u8;
}
impl crate::IsEnum for Protocolid {}
#[doc = "Field `PROTOCOLID` reader - Internal. Only to be used through TI provided API."]
pub type ProtocolidR = crate::FieldReader<Protocolid>;
impl ProtocolidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Protocolid> {
        match self.bits {
            15 => Some(Protocolid::Allones),
            0 => Some(Protocolid::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Protocolid::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Protocolid::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmcmd(&self) -> MdmcmdR {
        MdmcmdR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn protocolid(&self) -> ProtocolidR {
        ProtocolidR::new(((self.bits >> 20) & 0x0f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmapi_mcecmdin::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmapiMcecmdinSpec;
impl crate::RegisterSpec for MdmapiMcecmdinSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmapi_mcecmdin::R`](R) reader structure"]
impl crate::Readable for MdmapiMcecmdinSpec {}
#[doc = "`reset()` method sets MDMAPI_MCECMDIN to value 0"]
impl crate::Resettable for MdmapiMcecmdinSpec {
    const RESET_VALUE: u32 = 0;
}
