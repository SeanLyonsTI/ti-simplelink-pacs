#[doc = "Register `API` reader"]
pub type R = crate::R<ApiSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Rfecmd {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Rfecmd> for u8 {
    #[inline(always)]
    fn from(variant: Rfecmd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rfecmd {
    type Ux = u8;
}
impl crate::IsEnum for Rfecmd {}
#[doc = "Field `RFECMD` reader - Internal. Only to be used through TI provided API."]
pub type RfecmdR = crate::FieldReader<Rfecmd>;
impl RfecmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rfecmd> {
        match self.bits {
            15 => Some(Rfecmd::Allones),
            0 => Some(Rfecmd::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Rfecmd::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Rfecmd::Allzeros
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
    pub fn rfecmd(&self) -> RfecmdR {
        RfecmdR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn protocolid(&self) -> ProtocolidR {
        ProtocolidR::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`api::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ApiSpec;
impl crate::RegisterSpec for ApiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`api::R`](R) reader structure"]
impl crate::Readable for ApiSpec {}
#[doc = "`reset()` method sets API to value 0"]
impl crate::Resettable for ApiSpec {
    const RESET_VALUE: u32 = 0;
}
