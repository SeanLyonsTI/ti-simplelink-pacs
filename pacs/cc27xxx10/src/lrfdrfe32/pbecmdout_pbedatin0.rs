#[doc = "Register `PBECMDOUT_PBEDATIN0` reader"]
pub type R = crate::R<PbecmdoutPbedatin0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Pbedatin0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Pbedatin0Val> for u16 {
    #[inline(always)]
    fn from(variant: Pbedatin0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pbedatin0Val {
    type Ux = u16;
}
impl crate::IsEnum for Pbedatin0Val {}
#[doc = "Field `PBEDATIN0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Pbedatin0ValR = crate::FieldReader<Pbedatin0Val>;
impl Pbedatin0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pbedatin0Val> {
        match self.bits {
            65535 => Some(Pbedatin0Val::Allones),
            0 => Some(Pbedatin0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Pbedatin0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Pbedatin0Val::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PbecmdoutVal {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<PbecmdoutVal> for u8 {
    #[inline(always)]
    fn from(variant: PbecmdoutVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PbecmdoutVal {
    type Ux = u8;
}
impl crate::IsEnum for PbecmdoutVal {}
#[doc = "Field `PBECMDOUT_VAL` reader - Internal. Only to be used through TI provided API."]
pub type PbecmdoutValR = crate::FieldReader<PbecmdoutVal>;
impl PbecmdoutValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PbecmdoutVal> {
        match self.bits {
            15 => Some(PbecmdoutVal::Allones),
            0 => Some(PbecmdoutVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == PbecmdoutVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == PbecmdoutVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbedatin0_val(&self) -> Pbedatin0ValR {
        Pbedatin0ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbecmdout_val(&self) -> PbecmdoutValR {
        PbecmdoutValR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbecmdout_pbedatin0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PbecmdoutPbedatin0Spec;
impl crate::RegisterSpec for PbecmdoutPbedatin0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pbecmdout_pbedatin0::R`](R) reader structure"]
impl crate::Readable for PbecmdoutPbedatin0Spec {}
#[doc = "`reset()` method sets PBECMDOUT_PBEDATIN0 to value 0"]
impl crate::Resettable for PbecmdoutPbedatin0Spec {
    const RESET_VALUE: u32 = 0;
}
