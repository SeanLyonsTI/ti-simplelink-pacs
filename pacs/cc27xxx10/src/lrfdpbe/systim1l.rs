#[doc = "Register `SYSTIM1L` reader"]
pub type R = crate::R<Systim1lSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Vallsb {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            1 => Some(Vallsb::One),
            0 => Some(Vallsb::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Vallsb::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Vallsb::Zero
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vallsb(&self) -> VallsbR {
        VallsbR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim1l::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Systim1lSpec;
impl crate::RegisterSpec for Systim1lSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`systim1l::R`](R) reader structure"]
impl crate::Readable for Systim1lSpec {}
#[doc = "`reset()` method sets SYSTIM1L to value 0"]
impl crate::Resettable for Systim1lSpec {
    const RESET_VALUE: u32 = 0;
}
