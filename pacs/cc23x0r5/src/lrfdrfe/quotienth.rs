#[doc = "Register `QUOTIENTH` reader"]
pub type R = crate::R<QuotienthSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Valmsb {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Valmsb> for u16 {
    #[inline(always)]
    fn from(variant: Valmsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Valmsb {
    type Ux = u16;
}
impl crate::IsEnum for Valmsb {}
#[doc = "Field `VALMSB` reader - Internal. Only to be used through TI provided API."]
pub type ValmsbR = crate::FieldReader<Valmsb>;
impl ValmsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Valmsb> {
        match self.bits {
            65535 => Some(Valmsb::Allones),
            0 => Some(Valmsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Valmsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Valmsb::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn valmsb(&self) -> ValmsbR {
        ValmsbR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`quotienth::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QuotienthSpec;
impl crate::RegisterSpec for QuotienthSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`quotienth::R`](R) reader structure"]
impl crate::Readable for QuotienthSpec {}
#[doc = "`reset()` method sets QUOTIENTH to value 0"]
impl crate::Resettable for QuotienthSpec {
    const RESET_VALUE: u32 = 0;
}
