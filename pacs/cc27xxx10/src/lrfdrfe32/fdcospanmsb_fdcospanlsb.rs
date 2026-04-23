#[doc = "Register `FDCOSPANMSB_FDCOSPANLSB` reader"]
pub type R = crate::R<FdcospanmsbFdcospanlsbSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum FdcospanlsbVal {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<FdcospanlsbVal> for u16 {
    #[inline(always)]
    fn from(variant: FdcospanlsbVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FdcospanlsbVal {
    type Ux = u16;
}
impl crate::IsEnum for FdcospanlsbVal {}
#[doc = "Field `FDCOSPANLSB_VAL` reader - Internal. Only to be used through TI provided API."]
pub type FdcospanlsbValR = crate::FieldReader<FdcospanlsbVal>;
impl FdcospanlsbValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FdcospanlsbVal> {
        match self.bits {
            65535 => Some(FdcospanlsbVal::Allones),
            0 => Some(FdcospanlsbVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == FdcospanlsbVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == FdcospanlsbVal::Allzeros
    }
}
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
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fdcospanlsb_val(&self) -> FdcospanlsbValR {
        FdcospanlsbValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fdcospanmsb_val(&self) -> FdcospanmsbValR {
        FdcospanmsbValR::new(((self.bits >> 16) & 7) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fdcospanmsb_fdcospanlsb::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FdcospanmsbFdcospanlsbSpec;
impl crate::RegisterSpec for FdcospanmsbFdcospanlsbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fdcospanmsb_fdcospanlsb::R`](R) reader structure"]
impl crate::Readable for FdcospanmsbFdcospanlsbSpec {}
#[doc = "`reset()` method sets FDCOSPANMSB_FDCOSPANLSB to value 0"]
impl crate::Resettable for FdcospanmsbFdcospanlsbSpec {
    const RESET_VALUE: u32 = 0;
}
