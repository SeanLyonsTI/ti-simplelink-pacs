#[doc = "Register `PHASTA` reader"]
pub type R = crate::R<PhastaSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Busy {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Busy = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Idle = 0,
}
impl From<Busy> for u8 {
    #[inline(always)]
    fn from(variant: Busy) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Busy {
    type Ux = u8;
}
impl crate::IsEnum for Busy {}
#[doc = "Field `BUSY` reader - Internal. Only to be used through TI provided API."]
pub type BusyR = crate::FieldReader<Busy>;
impl BusyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Busy> {
        match self.bits {
            1 => Some(Busy::Busy),
            0 => Some(Busy::Idle),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == Busy::Busy
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == Busy::Idle
    }
}
impl R {
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 16) & 3) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phasta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PhastaSpec;
impl crate::RegisterSpec for PhastaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`phasta::R`](R) reader structure"]
impl crate::Readable for PhastaSpec {}
#[doc = "`reset()` method sets PHASTA to value 0"]
impl crate::Resettable for PhastaSpec {
    const RESET_VALUE: u32 = 0;
}
