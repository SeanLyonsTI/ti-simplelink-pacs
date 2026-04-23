#[doc = "Register `RXFREADABLE_RXFWRITABLE` reader"]
pub type R = crate::R<RxfreadableRxfwritableSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum RxfwritableBytes {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfwritableBytes> for u16 {
    #[inline(always)]
    fn from(variant: RxfwritableBytes) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfwritableBytes {
    type Ux = u16;
}
impl crate::IsEnum for RxfwritableBytes {}
#[doc = "Field `RXFWRITABLE_BYTES` reader - Internal. Only to be used through TI provided API."]
pub type RxfwritableBytesR = crate::FieldReader<RxfwritableBytes>;
impl RxfwritableBytesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfwritableBytes> {
        match self.bits {
            1023 => Some(RxfwritableBytes::Allones),
            0 => Some(RxfwritableBytes::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfwritableBytes::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfwritableBytes::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum RxfreadableBytes {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<RxfreadableBytes> for u16 {
    #[inline(always)]
    fn from(variant: RxfreadableBytes) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RxfreadableBytes {
    type Ux = u16;
}
impl crate::IsEnum for RxfreadableBytes {}
#[doc = "Field `RXFREADABLE_BYTES` reader - Internal. Only to be used through TI provided API."]
pub type RxfreadableBytesR = crate::FieldReader<RxfreadableBytes>;
impl RxfreadableBytesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RxfreadableBytes> {
        match self.bits {
            1023 => Some(RxfreadableBytes::Allones),
            0 => Some(RxfreadableBytes::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == RxfreadableBytes::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == RxfreadableBytes::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfwritable_bytes(&self) -> RxfwritableBytesR {
        RxfwritableBytesR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfreadable_bytes(&self) -> RxfreadableBytesR {
        RxfreadableBytesR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfreadable_rxfwritable::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxfreadableRxfwritableSpec;
impl crate::RegisterSpec for RxfreadableRxfwritableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxfreadable_rxfwritable::R`](R) reader structure"]
impl crate::Readable for RxfreadableRxfwritableSpec {}
#[doc = "`reset()` method sets RXFREADABLE_RXFWRITABLE to value 0"]
impl crate::Resettable for RxfreadableRxfwritableSpec {
    const RESET_VALUE: u32 = 0;
}
