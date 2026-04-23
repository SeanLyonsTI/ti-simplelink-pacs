#[doc = "Register `MCECMDOUT_MCEDATIN0` reader"]
pub type R = crate::R<McecmdoutMcedatin0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Mcedatin0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Mcedatin0Val> for u16 {
    #[inline(always)]
    fn from(variant: Mcedatin0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mcedatin0Val {
    type Ux = u16;
}
impl crate::IsEnum for Mcedatin0Val {}
#[doc = "Field `MCEDATIN0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Mcedatin0ValR = crate::FieldReader<Mcedatin0Val>;
impl Mcedatin0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mcedatin0Val> {
        match self.bits {
            65535 => Some(Mcedatin0Val::Allones),
            0 => Some(Mcedatin0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Mcedatin0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Mcedatin0Val::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum McecmdoutVal {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<McecmdoutVal> for u8 {
    #[inline(always)]
    fn from(variant: McecmdoutVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for McecmdoutVal {
    type Ux = u8;
}
impl crate::IsEnum for McecmdoutVal {}
#[doc = "Field `MCECMDOUT_VAL` reader - Internal. Only to be used through TI provided API."]
pub type McecmdoutValR = crate::FieldReader<McecmdoutVal>;
impl McecmdoutValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<McecmdoutVal> {
        match self.bits {
            15 => Some(McecmdoutVal::Allones),
            0 => Some(McecmdoutVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == McecmdoutVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == McecmdoutVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mcedatin0_val(&self) -> Mcedatin0ValR {
        Mcedatin0ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mcecmdout_val(&self) -> McecmdoutValR {
        McecmdoutValR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcecmdout_mcedatin0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McecmdoutMcedatin0Spec;
impl crate::RegisterSpec for McecmdoutMcedatin0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcecmdout_mcedatin0::R`](R) reader structure"]
impl crate::Readable for McecmdoutMcedatin0Spec {}
#[doc = "`reset()` method sets MCECMDOUT_MCEDATIN0 to value 0"]
impl crate::Resettable for McecmdoutMcedatin0Spec {
    const RESET_VALUE: u32 = 0;
}
