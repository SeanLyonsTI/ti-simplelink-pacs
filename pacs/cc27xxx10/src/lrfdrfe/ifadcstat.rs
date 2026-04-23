#[doc = "Register `IFADCSTAT` reader"]
pub type R = crate::R<IfadcstatSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantcaldone {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ready = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NotReady = 0,
}
impl From<Quantcaldone> for bool {
    #[inline(always)]
    fn from(variant: Quantcaldone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `QUANTCALDONE` reader - Internal. Only to be used through TI provided API."]
pub type QuantcaldoneR = crate::BitReader<Quantcaldone>;
impl QuantcaldoneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Quantcaldone {
        match self.bits {
            true => Quantcaldone::Ready,
            false => Quantcaldone::NotReady,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ready(&self) -> bool {
        *self == Quantcaldone::Ready
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_not_ready(&self) -> bool {
        *self == Quantcaldone::NotReady
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Quantcalval {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Comp1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Comp0 = 0,
}
impl From<Quantcalval> for u8 {
    #[inline(always)]
    fn from(variant: Quantcalval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Quantcalval {
    type Ux = u8;
}
impl crate::IsEnum for Quantcalval {}
#[doc = "Field `QUANTCALVAL` reader - Internal. Only to be used through TI provided API."]
pub type QuantcalvalR = crate::FieldReader<Quantcalval>;
impl QuantcalvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Quantcalval> {
        match self.bits {
            1 => Some(Quantcalval::Comp1),
            0 => Some(Quantcalval::Comp0),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_comp1(&self) -> bool {
        *self == Quantcalval::Comp1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_comp0(&self) -> bool {
        *self == Quantcalval::Comp0
    }
}
impl R {
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn quantcaldone(&self) -> QuantcaldoneR {
        QuantcaldoneR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn quantcalval(&self) -> QuantcalvalR {
        QuantcalvalR::new(((self.bits >> 2) & 0x1f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadcstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IfadcstatSpec;
impl crate::RegisterSpec for IfadcstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifadcstat::R`](R) reader structure"]
impl crate::Readable for IfadcstatSpec {}
#[doc = "`reset()` method sets IFADCSTAT to value 0"]
impl crate::Resettable for IfadcstatSpec {
    const RESET_VALUE: u32 = 0;
}
