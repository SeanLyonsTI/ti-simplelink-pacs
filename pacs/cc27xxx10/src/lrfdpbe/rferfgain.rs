#[doc = "Register `RFERFGAIN` reader"]
pub type R = crate::R<RferfgainSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dbgain {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Dbgain> for u8 {
    #[inline(always)]
    fn from(variant: Dbgain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dbgain {
    type Ux = u8;
}
impl crate::IsEnum for Dbgain {}
#[doc = "Field `DBGAIN` reader - Internal. Only to be used through TI provided API."]
pub type DbgainR = crate::FieldReader<Dbgain>;
impl DbgainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dbgain> {
        match self.bits {
            255 => Some(Dbgain::Allones),
            0 => Some(Dbgain::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Dbgain::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Dbgain::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dbgain(&self) -> DbgainR {
        DbgainR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rferfgain::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RferfgainSpec;
impl crate::RegisterSpec for RferfgainSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rferfgain::R`](R) reader structure"]
impl crate::Readable for RferfgainSpec {}
#[doc = "`reset()` method sets RFERFGAIN to value 0"]
impl crate::Resettable for RferfgainSpec {
    const RESET_VALUE: u32 = 0;
}
