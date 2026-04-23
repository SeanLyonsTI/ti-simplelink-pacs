#[doc = "Register `RSSI_MAGNACC1` reader"]
pub type R = crate::R<RssiMagnacc1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Magnacc1Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Magnacc1Val> for u16 {
    #[inline(always)]
    fn from(variant: Magnacc1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Magnacc1Val {
    type Ux = u16;
}
impl crate::IsEnum for Magnacc1Val {}
#[doc = "Field `MAGNACC1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Magnacc1ValR = crate::FieldReader<Magnacc1Val>;
impl Magnacc1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Magnacc1Val> {
        match self.bits {
            65535 => Some(Magnacc1Val::Allones),
            0 => Some(Magnacc1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Magnacc1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Magnacc1Val::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RssiVal {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RssiVal> for u8 {
    #[inline(always)]
    fn from(variant: RssiVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RssiVal {
    type Ux = u8;
}
impl crate::IsEnum for RssiVal {}
#[doc = "Field `RSSI_VAL` reader - Internal. Only to be used through TI provided API."]
pub type RssiValR = crate::FieldReader<RssiVal>;
impl RssiValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RssiVal> {
        match self.bits {
            255 => Some(RssiVal::Allones),
            0 => Some(RssiVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RssiVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RssiVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn magnacc1_val(&self) -> Magnacc1ValR {
        Magnacc1ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rssi_val(&self) -> RssiValR {
        RssiValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rssi_magnacc1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RssiMagnacc1Spec;
impl crate::RegisterSpec for RssiMagnacc1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rssi_magnacc1::R`](R) reader structure"]
impl crate::Readable for RssiMagnacc1Spec {}
#[doc = "`reset()` method sets RSSI_MAGNACC1 to value 0"]
impl crate::Resettable for RssiMagnacc1Spec {
    const RESET_VALUE: u32 = 0;
}
