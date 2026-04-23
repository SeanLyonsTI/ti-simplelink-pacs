#[doc = "Register `SYSTIM2H` reader"]
pub type R = crate::R<Systim2hSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Valmsb {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
            1 => Some(Valmsb::One),
            0 => Some(Valmsb::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Valmsb::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Valmsb::Zero
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn valmsb(&self) -> ValmsbR {
        ValmsbR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`systim2h::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Systim2hSpec;
impl crate::RegisterSpec for Systim2hSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`systim2h::R`](R) reader structure"]
impl crate::Readable for Systim2hSpec {}
#[doc = "`reset()` method sets SYSTIM2H to value 0"]
impl crate::Resettable for Systim2hSpec {
    const RESET_VALUE: u32 = 0;
}
