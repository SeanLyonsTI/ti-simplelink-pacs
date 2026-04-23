#[doc = "Register `FREQ_MDMMSGBOX` reader"]
pub type R = crate::R<FreqMdmmsgboxSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Value {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Value> for u8 {
    #[inline(always)]
    fn from(variant: Value) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Value {
    type Ux = u8;
}
impl crate::IsEnum for Value {}
#[doc = "Field `VALUE` reader - Internal. Only to be used through TI provided API."]
pub type ValueR = crate::FieldReader<Value>;
impl ValueR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Value> {
        match self.bits {
            255 => Some(Value::Allones),
            0 => Some(Value::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Value::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Value::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Offset {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Offset> for u16 {
    #[inline(always)]
    fn from(variant: Offset) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Offset {
    type Ux = u16;
}
impl crate::IsEnum for Offset {}
#[doc = "Field `OFFSET` reader - Internal. Only to be used through TI provided API."]
pub type OffsetR = crate::FieldReader<Offset>;
impl OffsetR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Offset> {
        match self.bits {
            65535 => Some(Offset::Allones),
            0 => Some(Offset::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Offset::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Offset::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn offset(&self) -> OffsetR {
        OffsetR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`freq_mdmmsgbox::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FreqMdmmsgboxSpec;
impl crate::RegisterSpec for FreqMdmmsgboxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_mdmmsgbox::R`](R) reader structure"]
impl crate::Readable for FreqMdmmsgboxSpec {}
#[doc = "`reset()` method sets FREQ_MDMMSGBOX to value 0"]
impl crate::Resettable for FreqMdmmsgboxSpec {
    const RESET_VALUE: u32 = 0;
}
