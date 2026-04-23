#[doc = "Register `CMDPAR1_CMDPAR0` reader"]
pub type R = crate::R<Cmdpar1Cmdpar0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Cmdpar0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cmdpar0Val> for u16 {
    #[inline(always)]
    fn from(variant: Cmdpar0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cmdpar0Val {
    type Ux = u16;
}
impl crate::IsEnum for Cmdpar0Val {}
#[doc = "Field `CMDPAR0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Cmdpar0ValR = crate::FieldReader<Cmdpar0Val>;
impl Cmdpar0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cmdpar0Val> {
        match self.bits {
            65535 => Some(Cmdpar0Val::Allones),
            0 => Some(Cmdpar0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cmdpar0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cmdpar0Val::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Cmdpar1Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cmdpar1Val> for u16 {
    #[inline(always)]
    fn from(variant: Cmdpar1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cmdpar1Val {
    type Ux = u16;
}
impl crate::IsEnum for Cmdpar1Val {}
#[doc = "Field `CMDPAR1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Cmdpar1ValR = crate::FieldReader<Cmdpar1Val>;
impl Cmdpar1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cmdpar1Val> {
        match self.bits {
            65535 => Some(Cmdpar1Val::Allones),
            0 => Some(Cmdpar1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cmdpar1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cmdpar1Val::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmdpar0_val(&self) -> Cmdpar0ValR {
        Cmdpar0ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmdpar1_val(&self) -> Cmdpar1ValR {
        Cmdpar1ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cmdpar1_cmdpar0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cmdpar1Cmdpar0Spec;
impl crate::RegisterSpec for Cmdpar1Cmdpar0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cmdpar1_cmdpar0::R`](R) reader structure"]
impl crate::Readable for Cmdpar1Cmdpar0Spec {}
#[doc = "`reset()` method sets CMDPAR1_CMDPAR0 to value 0"]
impl crate::Resettable for Cmdpar1Cmdpar0Spec {
    const RESET_VALUE: u32 = 0;
}
