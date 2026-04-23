#[doc = "Register `FDCOSPANLSB_DTSTRD` reader"]
pub type R = crate::R<FdcospanlsbDtstrdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Data {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Data> for u16 {
    #[inline(always)]
    fn from(variant: Data) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Data {
    type Ux = u16;
}
impl crate::IsEnum for Data {}
#[doc = "Field `DATA` reader - Internal. Only to be used through TI provided API."]
pub type DataR = crate::FieldReader<Data>;
impl DataR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Data> {
        match self.bits {
            65535 => Some(Data::Allones),
            0 => Some(Data::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Data::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Data::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u16 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u16;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            65535 => Some(Val::Allones),
            0 => Some(Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Val::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn data(&self) -> DataR {
        DataR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fdcospanlsb_dtstrd::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FdcospanlsbDtstrdSpec;
impl crate::RegisterSpec for FdcospanlsbDtstrdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fdcospanlsb_dtstrd::R`](R) reader structure"]
impl crate::Readable for FdcospanlsbDtstrdSpec {}
#[doc = "`reset()` method sets FDCOSPANLSB_DTSTRD to value 0"]
impl crate::Resettable for FdcospanlsbDtstrdSpec {
    const RESET_VALUE: u32 = 0;
}
