#[doc = "Register `MDMMSGBOX` reader"]
pub type R = crate::R<MdmmsgboxSpec>;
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
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmmsgbox::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmmsgboxSpec;
impl crate::RegisterSpec for MdmmsgboxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmmsgbox::R`](R) reader structure"]
impl crate::Readable for MdmmsgboxSpec {}
#[doc = "`reset()` method sets MDMMSGBOX to value 0"]
impl crate::Resettable for MdmmsgboxSpec {
    const RESET_VALUE: u32 = 0;
}
