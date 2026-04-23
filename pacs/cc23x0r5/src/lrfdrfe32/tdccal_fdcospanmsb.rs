#[doc = "Register `TDCCAL_FDCOSPANMSB` reader"]
pub type R = crate::R<TdccalFdcospanmsbSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FdcospanmsbVal {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Allones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<FdcospanmsbVal> for u8 {
    #[inline(always)]
    fn from(variant: FdcospanmsbVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FdcospanmsbVal {
    type Ux = u8;
}
impl crate::IsEnum for FdcospanmsbVal {}
#[doc = "Field `FDCOSPANMSB_VAL` reader - Internal. Only to be used through TI provided API."]
pub type FdcospanmsbValR = crate::FieldReader<FdcospanmsbVal>;
impl FdcospanmsbValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FdcospanmsbVal> {
        match self.bits {
            7 => Some(FdcospanmsbVal::Allones),
            0 => Some(FdcospanmsbVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == FdcospanmsbVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == FdcospanmsbVal::Allzeros
    }
}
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
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fdcospanmsb_val(&self) -> FdcospanmsbValR {
        FdcospanmsbValR::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdccal_val(&self) -> TdccalValR {
        TdccalValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdccal_fdcospanmsb::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdccalFdcospanmsbSpec;
impl crate::RegisterSpec for TdccalFdcospanmsbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdccal_fdcospanmsb::R`](R) reader structure"]
impl crate::Readable for TdccalFdcospanmsbSpec {}
#[doc = "`reset()` method sets TDCCAL_FDCOSPANMSB to value 0"]
impl crate::Resettable for TdccalFdcospanmsbSpec {
    const RESET_VALUE: u32 = 0;
}
