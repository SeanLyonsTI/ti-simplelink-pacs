#[doc = "Register `TXFREADABLE_TXFWRITABLE` reader"]
pub type R = crate::R<TxfreadableTxfwritableSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TxfwritableBytes {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfwritableBytes> for u16 {
    #[inline(always)]
    fn from(variant: TxfwritableBytes) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfwritableBytes {
    type Ux = u16;
}
impl crate::IsEnum for TxfwritableBytes {}
#[doc = "Field `TXFWRITABLE_BYTES` reader - Internal. Only to be used through TI provided API."]
pub type TxfwritableBytesR = crate::FieldReader<TxfwritableBytes>;
impl TxfwritableBytesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfwritableBytes> {
        match self.bits {
            1023 => Some(TxfwritableBytes::Allones),
            0 => Some(TxfwritableBytes::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TxfwritableBytes::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfwritableBytes::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TxfreadableBytes {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TxfreadableBytes> for u16 {
    #[inline(always)]
    fn from(variant: TxfreadableBytes) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TxfreadableBytes {
    type Ux = u16;
}
impl crate::IsEnum for TxfreadableBytes {}
#[doc = "Field `TXFREADABLE_BYTES` reader - Internal. Only to be used through TI provided API."]
pub type TxfreadableBytesR = crate::FieldReader<TxfreadableBytes>;
impl TxfreadableBytesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TxfreadableBytes> {
        match self.bits {
            1023 => Some(TxfreadableBytes::Allones),
            0 => Some(TxfreadableBytes::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TxfreadableBytes::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TxfreadableBytes::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfwritable_bytes(&self) -> TxfwritableBytesR {
        TxfwritableBytesR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfreadable_bytes(&self) -> TxfreadableBytesR {
        TxfreadableBytesR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfreadable_txfwritable::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxfreadableTxfwritableSpec;
impl crate::RegisterSpec for TxfreadableTxfwritableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txfreadable_txfwritable::R`](R) reader structure"]
impl crate::Readable for TxfreadableTxfwritableSpec {}
#[doc = "`reset()` method sets TXFREADABLE_TXFWRITABLE to value 0"]
impl crate::Resettable for TxfreadableTxfwritableSpec {
    const RESET_VALUE: u32 = 0;
}
