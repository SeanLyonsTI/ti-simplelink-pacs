#[doc = "Register `APP_AUTH` reader"]
pub type R = crate::R<AppAuthSpec>;
#[doc = "Controls invasive debug enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dbgen {
    #[doc = "1: Invasive debug enabled"]
    En = 1,
    #[doc = "0: Invasive debug disabled"]
    Dis = 0,
}
impl From<Dbgen> for bool {
    #[inline(always)]
    fn from(variant: Dbgen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DBGEN` reader - Controls invasive debug enable."]
pub type DbgenR = crate::BitReader<Dbgen>;
impl DbgenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dbgen {
        match self.bits {
            true => Dbgen::En,
            false => Dbgen::Dis,
        }
    }
    #[doc = "Invasive debug enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dbgen::En
    }
    #[doc = "Invasive debug disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dbgen::Dis
    }
}
#[doc = "Controls non-invasive debug enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Niden {
    #[doc = "1: Non-invasive debug enabled"]
    En = 1,
    #[doc = "0: Non-invasive debug disabled"]
    Dis = 0,
}
impl From<Niden> for bool {
    #[inline(always)]
    fn from(variant: Niden) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `NIDEN` reader - Controls non-invasive debug enable."]
pub type NidenR = crate::BitReader<Niden>;
impl NidenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Niden {
        match self.bits {
            true => Niden::En,
            false => Niden::Dis,
        }
    }
    #[doc = "Non-invasive debug enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Niden::En
    }
    #[doc = "Non-invasive debug disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Niden::Dis
    }
}
impl R {
    #[doc = "Bit 0 - Controls invasive debug enable."]
    #[inline(always)]
    pub fn dbgen(&self) -> DbgenR {
        DbgenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Controls non-invasive debug enable."]
    #[inline(always)]
    pub fn niden(&self) -> NidenR {
        NidenR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "This register indicates the debug privileges of ARM Cortex CPU.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`app_auth::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AppAuthSpec;
impl crate::RegisterSpec for AppAuthSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`app_auth::R`](R) reader structure"]
impl crate::Readable for AppAuthSpec {}
#[doc = "`reset()` method sets APP_AUTH to value 0"]
impl crate::Resettable for AppAuthSpec {
    const RESET_VALUE: u32 = 0;
}
