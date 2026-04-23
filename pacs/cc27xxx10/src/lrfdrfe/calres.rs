#[doc = "Register `CALRES` reader"]
pub type R = crate::R<CalresSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Crscode {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Crscode> for u8 {
    #[inline(always)]
    fn from(variant: Crscode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Crscode {
    type Ux = u8;
}
impl crate::IsEnum for Crscode {}
#[doc = "Field `CRSCODE` reader - Internal. Only to be used through TI provided API."]
pub type CrscodeR = crate::FieldReader<Crscode>;
impl CrscodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Crscode> {
        match self.bits {
            15 => Some(Crscode::Allones),
            0 => Some(Crscode::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Crscode::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Crscode::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Midcode {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Midcode> for u8 {
    #[inline(always)]
    fn from(variant: Midcode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Midcode {
    type Ux = u8;
}
impl crate::IsEnum for Midcode {}
#[doc = "Field `MIDCODE` reader - Internal. Only to be used through TI provided API."]
pub type MidcodeR = crate::FieldReader<Midcode>;
impl MidcodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Midcode> {
        match self.bits {
            63 => Some(Midcode::Allones),
            0 => Some(Midcode::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Midcode::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Midcode::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn crscode(&self) -> CrscodeR {
        CrscodeR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn midcode(&self) -> MidcodeR {
        MidcodeR::new(((self.bits >> 4) & 0x3f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`calres::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CalresSpec;
impl crate::RegisterSpec for CalresSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`calres::R`](R) reader structure"]
impl crate::Readable for CalresSpec {}
#[doc = "`reset()` method sets CALRES to value 0"]
impl crate::Resettable for CalresSpec {
    const RESET_VALUE: u32 = 0;
}
