#[doc = "Register `TRCCTL_TIMCAPT1` reader"]
pub type R = crate::R<TrcctlTimcapt1Spec>;
#[doc = "Register `TRCCTL_TIMCAPT1` writer"]
pub type W = crate::W<TrcctlTimcapt1Spec>;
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
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Send {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Send> for bool {
    #[inline(always)]
    fn from(variant: Send) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEND` writer - Internal. Only to be used through TI provided API."]
pub type SendW<'a, REG> = crate::BitWriter<'a, REG, Send>;
impl<'a, REG> SendW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Send::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Send::Zero)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn send(&mut self) -> SendW<TrcctlTimcapt1Spec> {
        SendW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trcctl_timcapt1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trcctl_timcapt1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TrcctlTimcapt1Spec;
impl crate::RegisterSpec for TrcctlTimcapt1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trcctl_timcapt1::R`](R) reader structure"]
impl crate::Readable for TrcctlTimcapt1Spec {}
#[doc = "`write(|w| ..)` method takes [`trcctl_timcapt1::W`](W) writer structure"]
impl crate::Writable for TrcctlTimcapt1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TRCCTL_TIMCAPT1 to value 0"]
impl crate::Resettable for TrcctlTimcapt1Spec {
    const RESET_VALUE: u32 = 0;
}
