#[doc = "Register `SYNC0` reader"]
pub type R = crate::R<Sync0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Swa15c0 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Swa15c0> for u16 {
    #[inline(always)]
    fn from(variant: Swa15c0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Swa15c0 {
    type Ux = u16;
}
impl crate::IsEnum for Swa15c0 {}
#[doc = "Field `SWA15C0` reader - Internal. Only to be used through TI provided API."]
pub type Swa15c0R = crate::FieldReader<Swa15c0>;
impl Swa15c0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Swa15c0> {
        match self.bits {
            65535 => Some(Swa15c0::Allones),
            0 => Some(Swa15c0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Swa15c0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Swa15c0::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swa15c0(&self) -> Swa15c0R {
        Swa15c0R::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sync0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Sync0Spec;
impl crate::RegisterSpec for Sync0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sync0::R`](R) reader structure"]
impl crate::Readable for Sync0Spec {}
#[doc = "`reset()` method sets SYNC0 to value 0"]
impl crate::Resettable for Sync0Spec {
    const RESET_VALUE: u32 = 0;
}
