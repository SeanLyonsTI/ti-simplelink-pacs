#[doc = "Register `VITSTATE_VITAPMRDBACK` reader"]
pub type R = crate::R<VitstateVitapmrdbackSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum VitapmrdbackValue {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<VitapmrdbackValue> for u16 {
    #[inline(always)]
    fn from(variant: VitapmrdbackValue) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for VitapmrdbackValue {
    type Ux = u16;
}
impl crate::IsEnum for VitapmrdbackValue {}
#[doc = "Field `VITAPMRDBACK_VALUE` reader - Internal. Only to be used through TI provided API."]
pub type VitapmrdbackValueR = crate::FieldReader<VitapmrdbackValue>;
impl VitapmrdbackValueR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<VitapmrdbackValue> {
        match self.bits {
            1023 => Some(VitapmrdbackValue::Allones),
            0 => Some(VitapmrdbackValue::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == VitapmrdbackValue::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == VitapmrdbackValue::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum VitstateValue {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Allones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<VitstateValue> for u8 {
    #[inline(always)]
    fn from(variant: VitstateValue) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for VitstateValue {
    type Ux = u8;
}
impl crate::IsEnum for VitstateValue {}
#[doc = "Field `VITSTATE_VALUE` reader - Internal. Only to be used through TI provided API."]
pub type VitstateValueR = crate::FieldReader<VitstateValue>;
impl VitstateValueR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<VitstateValue> {
        match self.bits {
            7 => Some(VitstateValue::Allones),
            0 => Some(VitstateValue::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == VitstateValue::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == VitstateValue::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vitapmrdback_value(&self) -> VitapmrdbackValueR {
        VitapmrdbackValueR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vitstate_value(&self) -> VitstateValueR {
        VitstateValueR::new(((self.bits >> 16) & 7) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitstate_vitapmrdback::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VitstateVitapmrdbackSpec;
impl crate::RegisterSpec for VitstateVitapmrdbackSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vitstate_vitapmrdback::R`](R) reader structure"]
impl crate::Readable for VitstateVitapmrdbackSpec {}
#[doc = "`reset()` method sets VITSTATE_VITAPMRDBACK to value 0"]
impl crate::Resettable for VitstateVitapmrdbackSpec {
    const RESET_VALUE: u32 = 0;
}
