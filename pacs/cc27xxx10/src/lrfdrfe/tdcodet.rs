#[doc = "Register `TDCODET` reader"]
pub type R = crate::R<TdcodetSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Flags {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Allones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Flags> for u8 {
    #[inline(always)]
    fn from(variant: Flags) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Flags {
    type Ux = u8;
}
impl crate::IsEnum for Flags {}
#[doc = "Field `FLAGS` reader - Internal. Only to be used through TI provided API."]
pub type FlagsR = crate::FieldReader<Flags>;
impl FlagsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Flags> {
        match self.bits {
            7 => Some(Flags::Allones),
            0 => Some(Flags::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Flags::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Flags::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn flags(&self) -> FlagsR {
        FlagsR::new((self.bits & 7) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcodet::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcodetSpec;
impl crate::RegisterSpec for TdcodetSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcodet::R`](R) reader structure"]
impl crate::Readable for TdcodetSpec {}
#[doc = "`reset()` method sets TDCODET to value 0"]
impl crate::Resettable for TdcodetSpec {
    const RESET_VALUE: u32 = 0;
}
