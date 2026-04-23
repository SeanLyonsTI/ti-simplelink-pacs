#[doc = "Register `SYNC3` reader"]
pub type R = crate::R<Sync3Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Swb31c16 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Swb31c16> for u16 {
    #[inline(always)]
    fn from(variant: Swb31c16) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Swb31c16 {
    type Ux = u16;
}
impl crate::IsEnum for Swb31c16 {}
#[doc = "Field `SWB31C16` reader - Internal. Only to be used through TI provided API."]
pub type Swb31c16R = crate::FieldReader<Swb31c16>;
impl Swb31c16R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Swb31c16> {
        match self.bits {
            65535 => Some(Swb31c16::Allones),
            0 => Some(Swb31c16::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Swb31c16::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Swb31c16::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swb31c16(&self) -> Swb31c16R {
        Swb31c16R::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sync3::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Sync3Spec;
impl crate::RegisterSpec for Sync3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sync3::R`](R) reader structure"]
impl crate::Readable for Sync3Spec {}
#[doc = "`reset()` method sets SYNC3 to value 0"]
impl crate::Resettable for Sync3Spec {
    const RESET_VALUE: u32 = 0;
}
