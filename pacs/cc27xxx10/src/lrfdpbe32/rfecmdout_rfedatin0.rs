#[doc = "Register `RFECMDOUT_RFEDATIN0` reader"]
pub type R = crate::R<RfecmdoutRfedatin0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Rfedatin0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Rfedatin0Val> for u16 {
    #[inline(always)]
    fn from(variant: Rfedatin0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rfedatin0Val {
    type Ux = u16;
}
impl crate::IsEnum for Rfedatin0Val {}
#[doc = "Field `RFEDATIN0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Rfedatin0ValR = crate::FieldReader<Rfedatin0Val>;
impl Rfedatin0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rfedatin0Val> {
        match self.bits {
            65535 => Some(Rfedatin0Val::Allones),
            0 => Some(Rfedatin0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Rfedatin0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Rfedatin0Val::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RfecmdoutVal {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RfecmdoutVal> for u8 {
    #[inline(always)]
    fn from(variant: RfecmdoutVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RfecmdoutVal {
    type Ux = u8;
}
impl crate::IsEnum for RfecmdoutVal {}
#[doc = "Field `RFECMDOUT_VAL` reader - Internal. Only to be used through TI provided API."]
pub type RfecmdoutValR = crate::FieldReader<RfecmdoutVal>;
impl RfecmdoutValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RfecmdoutVal> {
        match self.bits {
            15 => Some(RfecmdoutVal::Allones),
            0 => Some(RfecmdoutVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RfecmdoutVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RfecmdoutVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfedatin0_val(&self) -> Rfedatin0ValR {
        Rfedatin0ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfecmdout_val(&self) -> RfecmdoutValR {
        RfecmdoutValR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfecmdout_rfedatin0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RfecmdoutRfedatin0Spec;
impl crate::RegisterSpec for RfecmdoutRfedatin0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfecmdout_rfedatin0::R`](R) reader structure"]
impl crate::Readable for RfecmdoutRfedatin0Spec {}
#[doc = "`reset()` method sets RFECMDOUT_RFEDATIN0 to value 0"]
impl crate::Resettable for RfecmdoutRfedatin0Spec {
    const RESET_VALUE: u32 = 0;
}
