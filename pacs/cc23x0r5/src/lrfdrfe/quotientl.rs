#[doc = "Register `QUOTIENTL` reader"]
pub type R = crate::R<QuotientlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Vallsb {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Vallsb> for u16 {
    #[inline(always)]
    fn from(variant: Vallsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Vallsb {
    type Ux = u16;
}
impl crate::IsEnum for Vallsb {}
#[doc = "Field `VALLSB` reader - Internal. Only to be used through TI provided API."]
pub type VallsbR = crate::FieldReader<Vallsb>;
impl VallsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Vallsb> {
        match self.bits {
            65535 => Some(Vallsb::Allones),
            0 => Some(Vallsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Vallsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Vallsb::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vallsb(&self) -> VallsbR {
        VallsbR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`quotientl::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QuotientlSpec;
impl crate::RegisterSpec for QuotientlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`quotientl::R`](R) reader structure"]
impl crate::Readable for QuotientlSpec {}
#[doc = "`reset()` method sets QUOTIENTL to value 0"]
impl crate::Resettable for QuotientlSpec {
    const RESET_VALUE: u32 = 0;
}
