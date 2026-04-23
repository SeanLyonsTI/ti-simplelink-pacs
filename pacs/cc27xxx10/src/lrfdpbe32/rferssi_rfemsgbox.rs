#[doc = "Register `RFERSSI_RFEMSGBOX` reader"]
pub type R = crate::R<RferssiRfemsgboxSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RfemsgboxVal {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RfemsgboxVal> for u8 {
    #[inline(always)]
    fn from(variant: RfemsgboxVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RfemsgboxVal {
    type Ux = u8;
}
impl crate::IsEnum for RfemsgboxVal {}
#[doc = "Field `RFEMSGBOX_VAL` reader - Internal. Only to be used through TI provided API."]
pub type RfemsgboxValR = crate::FieldReader<RfemsgboxVal>;
impl RfemsgboxValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RfemsgboxVal> {
        match self.bits {
            255 => Some(RfemsgboxVal::Allones),
            0 => Some(RfemsgboxVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RfemsgboxVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RfemsgboxVal::Allzeros
    }
}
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
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfemsgbox_val(&self) -> RfemsgboxValR {
        RfemsgboxValR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rferssi_val(&self) -> RferssiValR {
        RferssiValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rferssi_rfemsgbox::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RferssiRfemsgboxSpec;
impl crate::RegisterSpec for RferssiRfemsgboxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rferssi_rfemsgbox::R`](R) reader structure"]
impl crate::Readable for RferssiRfemsgboxSpec {}
#[doc = "`reset()` method sets RFERSSI_RFEMSGBOX to value 0"]
impl crate::Resettable for RferssiRfemsgboxSpec {
    const RESET_VALUE: u32 = 0;
}
