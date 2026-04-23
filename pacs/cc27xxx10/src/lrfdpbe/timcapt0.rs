#[doc = "Register `TIMCAPT0` reader"]
pub type R = crate::R<Timcapt0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Value {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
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
            65535 => Some(Value::Allones),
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
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timcapt0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timcapt0Spec;
impl crate::RegisterSpec for Timcapt0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timcapt0::R`](R) reader structure"]
impl crate::Readable for Timcapt0Spec {}
#[doc = "`reset()` method sets TIMCAPT0 to value 0"]
impl crate::Resettable for Timcapt0Spec {
    const RESET_VALUE: u32 = 0;
}
