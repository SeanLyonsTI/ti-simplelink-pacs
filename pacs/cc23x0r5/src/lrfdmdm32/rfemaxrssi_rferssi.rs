#[doc = "Register `RFEMAXRSSI_RFERSSI` reader"]
pub type R = crate::R<RfemaxrssiRferssiSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RferssiVal {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RferssiVal> for u8 {
    #[inline(always)]
    fn from(variant: RferssiVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RferssiVal {
    type Ux = u8;
}
impl crate::IsEnum for RferssiVal {}
#[doc = "Field `RFERSSI_VAL` reader - Internal. Only to be used through TI provided API."]
pub type RferssiValR = crate::FieldReader<RferssiVal>;
impl RferssiValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RferssiVal> {
        match self.bits {
            255 => Some(RferssiVal::Allones),
            0 => Some(RferssiVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RferssiVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RferssiVal::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RfemaxrssiVal {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RfemaxrssiVal> for u8 {
    #[inline(always)]
    fn from(variant: RfemaxrssiVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RfemaxrssiVal {
    type Ux = u8;
}
impl crate::IsEnum for RfemaxrssiVal {}
#[doc = "Field `RFEMAXRSSI_VAL` reader - Internal. Only to be used through TI provided API."]
pub type RfemaxrssiValR = crate::FieldReader<RfemaxrssiVal>;
impl RfemaxrssiValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RfemaxrssiVal> {
        match self.bits {
            255 => Some(RfemaxrssiVal::Allones),
            0 => Some(RfemaxrssiVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RfemaxrssiVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RfemaxrssiVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rferssi_val(&self) -> RferssiValR {
        RferssiValR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfemaxrssi_val(&self) -> RfemaxrssiValR {
        RfemaxrssiValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfemaxrssi_rferssi::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RfemaxrssiRferssiSpec;
impl crate::RegisterSpec for RfemaxrssiRferssiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfemaxrssi_rferssi::R`](R) reader structure"]
impl crate::Readable for RfemaxrssiRferssiSpec {}
#[doc = "`reset()` method sets RFEMAXRSSI_RFERSSI to value 0"]
impl crate::Resettable for RfemaxrssiRferssiSpec {
    const RESET_VALUE: u32 = 0;
}
