#[doc = "Register `TDCCALLOW_TDCCAL` reader"]
pub type R = crate::R<TdccallowTdccalSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TdccalVal {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TdccalVal> for u16 {
    #[inline(always)]
    fn from(variant: TdccalVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TdccalVal {
    type Ux = u16;
}
impl crate::IsEnum for TdccalVal {}
#[doc = "Field `TDCCAL_VAL` reader - Internal. Only to be used through TI provided API."]
pub type TdccalValR = crate::FieldReader<TdccalVal>;
impl TdccalValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TdccalVal> {
        match self.bits {
            65535 => Some(TdccalVal::Allones),
            0 => Some(TdccalVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TdccalVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TdccalVal::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum TdccallowVal {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TdccallowVal> for u16 {
    #[inline(always)]
    fn from(variant: TdccallowVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TdccallowVal {
    type Ux = u16;
}
impl crate::IsEnum for TdccallowVal {}
#[doc = "Field `TDCCALLOW_VAL` reader - Internal. Only to be used through TI provided API."]
pub type TdccallowValR = crate::FieldReader<TdccallowVal>;
impl TdccallowValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TdccallowVal> {
        match self.bits {
            65535 => Some(TdccallowVal::Allones),
            0 => Some(TdccallowVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TdccallowVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TdccallowVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdccal_val(&self) -> TdccalValR {
        TdccalValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdccallow_val(&self) -> TdccallowValR {
        TdccallowValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdccallow_tdccal::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdccallowTdccalSpec;
impl crate::RegisterSpec for TdccallowTdccalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdccallow_tdccal::R`](R) reader structure"]
impl crate::Readable for TdccallowTdccalSpec {}
#[doc = "`reset()` method sets TDCCALLOW_TDCCAL to value 0"]
impl crate::Resettable for TdccallowTdccalSpec {
    const RESET_VALUE: u32 = 0;
}
