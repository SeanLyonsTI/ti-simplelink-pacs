#[doc = "Register `VITAPMRDBACK` reader"]
pub type R = crate::R<VitapmrdbackSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Value {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Value> for u16 {
    #[inline(always)]
    fn from(variant: Value) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Value {
    type Ux = u16;
}
impl crate::IsEnum for Value {}
#[doc = "Field `VALUE` reader - Internal. Only to be used through TI provided API."]
pub type ValueR = crate::FieldReader<Value>;
impl ValueR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Value> {
        match self.bits {
            1023 => Some(Value::Allones),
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
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new((self.bits & 0x03ff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitapmrdback::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VitapmrdbackSpec;
impl crate::RegisterSpec for VitapmrdbackSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vitapmrdback::R`](R) reader structure"]
impl crate::Readable for VitapmrdbackSpec {}
#[doc = "`reset()` method sets VITAPMRDBACK to value 0"]
impl crate::Resettable for VitapmrdbackSpec {
    const RESET_VALUE: u32 = 0;
}
