#[doc = "Register `LIN2LOGOUT` reader"]
pub type R = crate::R<Lin2logoutSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Logval {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Allones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Logval> for u8 {
    #[inline(always)]
    fn from(variant: Logval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Logval {
    type Ux = u8;
}
impl crate::IsEnum for Logval {}
#[doc = "Field `LOGVAL` reader - Internal. Only to be used through TI provided API."]
pub type LogvalR = crate::FieldReader<Logval>;
impl LogvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Logval> {
        match self.bits {
            127 => Some(Logval::Allones),
            0 => Some(Logval::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Logval::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Logval::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn logval(&self) -> LogvalR {
        LogvalR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lin2logout::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Lin2logoutSpec;
impl crate::RegisterSpec for Lin2logoutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lin2logout::R`](R) reader structure"]
impl crate::Readable for Lin2logoutSpec {}
#[doc = "`reset()` method sets LIN2LOGOUT to value 0"]
impl crate::Resettable for Lin2logoutSpec {
    const RESET_VALUE: u32 = 0;
}
