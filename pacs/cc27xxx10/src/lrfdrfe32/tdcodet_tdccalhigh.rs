#[doc = "Register `TDCODET_TDCCALHIGH` reader"]
pub type R = crate::R<TdcodetTdccalhighSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u16 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u16;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            65535 => Some(Val::Allones),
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
pub enum Flags {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Allones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Flags> for u8 {
    #[inline(always)]
    fn from(variant: Flags) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Flags {
    type Ux = u8;
}
impl crate::IsEnum for Flags {}
#[doc = "Field `FLAGS` reader - Internal. Only to be used through TI provided API."]
pub type FlagsR = crate::FieldReader<Flags>;
impl FlagsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Flags> {
        match self.bits {
            7 => Some(Flags::Allones),
            0 => Some(Flags::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Flags::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Flags::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn flags(&self) -> FlagsR {
        FlagsR::new(((self.bits >> 16) & 7) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcodet_tdccalhigh::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcodetTdccalhighSpec;
impl crate::RegisterSpec for TdcodetTdccalhighSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcodet_tdccalhigh::R`](R) reader structure"]
impl crate::Readable for TdcodetTdccalhighSpec {}
#[doc = "`reset()` method sets TDCODET_TDCCALHIGH to value 0"]
impl crate::Resettable for TdcodetTdccalhighSpec {
    const RESET_VALUE: u32 = 0;
}
