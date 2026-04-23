#[doc = "Register `TXFWRITABLE` reader"]
pub type R = crate::R<TxfwritableSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Bytes {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Bytes> for u16 {
    #[inline(always)]
    fn from(variant: Bytes) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bytes {
    type Ux = u16;
}
impl crate::IsEnum for Bytes {}
#[doc = "Field `BYTES` reader - Internal. Only to be used through TI provided API."]
pub type BytesR = crate::FieldReader<Bytes>;
impl BytesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Bytes> {
        match self.bits {
            1023 => Some(Bytes::Allones),
            0 => Some(Bytes::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Bytes::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Bytes::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bytes(&self) -> BytesR {
        BytesR::new((self.bits & 0x03ff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfwritable::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxfwritableSpec;
impl crate::RegisterSpec for TxfwritableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txfwritable::R`](R) reader structure"]
impl crate::Readable for TxfwritableSpec {}
#[doc = "`reset()` method sets TXFWRITABLE to value 0"]
impl crate::Resettable for TxfwritableSpec {
    const RESET_VALUE: u32 = 0;
}
