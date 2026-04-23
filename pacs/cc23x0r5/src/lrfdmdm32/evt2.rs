#[doc = "Register `EVT2` reader"]
pub type R = crate::R<Evt2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1beapos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1beapos> for bool {
    #[inline(always)]
    fn from(variant: C1beapos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEAPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1beaposR = crate::BitReader<C1beapos>;
impl C1beaposR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1beapos {
        match self.bits {
            true => C1beapos::One,
            false => C1beapos::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1beapos::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1beapos::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1beaneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1beaneg> for bool {
    #[inline(always)]
    fn from(variant: C1beaneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEANEG` reader - Internal. Only to be used through TI provided API."]
pub type C1beanegR = crate::BitReader<C1beaneg>;
impl C1beanegR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1beaneg {
        match self.bits {
            true => C1beaneg::One,
            false => C1beaneg::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1beaneg::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1beaneg::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1beaany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1beaany> for bool {
    #[inline(always)]
    fn from(variant: C1beaany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEAANY` reader - Internal. Only to be used through TI provided API."]
pub type C1beaanyR = crate::BitReader<C1beaany>;
impl C1beaanyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1beaany {
        match self.bits {
            true => C1beaany::One,
            false => C1beaany::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1beaany::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1beaany::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebpos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bebpos> for bool {
    #[inline(always)]
    fn from(variant: C1bebpos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1bebposR = crate::BitReader<C1bebpos>;
impl C1bebposR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1bebpos {
        match self.bits {
            true => C1bebpos::One,
            false => C1bebpos::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1bebpos::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1bebpos::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bebneg> for bool {
    #[inline(always)]
    fn from(variant: C1bebneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1bebnegR = crate::BitReader<C1bebneg>;
impl C1bebnegR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1bebneg {
        match self.bits {
            true => C1bebneg::One,
            false => C1bebneg::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1bebneg::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1bebneg::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bebany> for bool {
    #[inline(always)]
    fn from(variant: C1bebany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBANY` reader - Internal. Only to be used through TI provided API."]
pub type C1bebanyR = crate::BitReader<C1bebany>;
impl C1bebanyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1bebany {
        match self.bits {
            true => C1bebany::One,
            false => C1bebany::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1bebany::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1bebany::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becpos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1becpos> for bool {
    #[inline(always)]
    fn from(variant: C1becpos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1becposR = crate::BitReader<C1becpos>;
impl C1becposR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becpos {
        match self.bits {
            true => C1becpos::One,
            false => C1becpos::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1becpos::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1becpos::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1becneg> for bool {
    #[inline(always)]
    fn from(variant: C1becneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1becnegR = crate::BitReader<C1becneg>;
impl C1becnegR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becneg {
        match self.bits {
            true => C1becneg::One,
            false => C1becneg::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1becneg::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1becneg::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1becany> for bool {
    #[inline(always)]
    fn from(variant: C1becany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECANY` reader - Internal. Only to be used through TI provided API."]
pub type C1becanyR = crate::BitReader<C1becany>;
impl C1becanyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becany {
        match self.bits {
            true => C1becany::One,
            false => C1becany::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1becany::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1becany::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becmbpos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1becmbpos> for bool {
    #[inline(always)]
    fn from(variant: C1becmbpos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECMBPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbposR = crate::BitReader<C1becmbpos>;
impl C1becmbposR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becmbpos {
        match self.bits {
            true => C1becmbpos::One,
            false => C1becmbpos::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1becmbpos::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1becmbpos::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becmbneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1becmbneg> for bool {
    #[inline(always)]
    fn from(variant: C1becmbneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECMBNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbnegR = crate::BitReader<C1becmbneg>;
impl C1becmbnegR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becmbneg {
        match self.bits {
            true => C1becmbneg::One,
            false => C1becmbneg::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1becmbneg::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1becmbneg::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becmbany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1becmbany> for bool {
    #[inline(always)]
    fn from(variant: C1becmbany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECMBANY` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbanyR = crate::BitReader<C1becmbany>;
impl C1becmbanyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becmbany {
        match self.bits {
            true => C1becmbany::One,
            false => C1becmbany::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1becmbany::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1becmbany::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebloaded {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bebloaded> for bool {
    #[inline(always)]
    fn from(variant: C1bebloaded) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBLOADED` reader - Internal. Only to be used through TI provided API."]
pub type C1bebloadedR = crate::BitReader<C1bebloaded>;
impl C1bebloadedR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1bebloaded {
        match self.bits {
            true => C1bebloaded::One,
            false => C1bebloaded::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == C1bebloaded::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == C1bebloaded::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpi0> for bool {
    #[inline(always)]
    fn from(variant: Gpi0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI0` reader - Internal. Only to be used through TI provided API."]
pub type Gpi0R = crate::BitReader<Gpi0>;
impl Gpi0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi0 {
        match self.bits {
            true => Gpi0::One,
            false => Gpi0::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpi0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpi0::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpi1> for bool {
    #[inline(always)]
    fn from(variant: Gpi1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI1` reader - Internal. Only to be used through TI provided API."]
pub type Gpi1R = crate::BitReader<Gpi1>;
impl Gpi1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi1 {
        match self.bits {
            true => Gpi1::One,
            false => Gpi1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpi1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpi1::Zero
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beapos(&self) -> C1beaposR {
        C1beaposR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beaneg(&self) -> C1beanegR {
        C1beanegR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beaany(&self) -> C1beaanyR {
        C1beaanyR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bebpos(&self) -> C1bebposR {
        C1bebposR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bebneg(&self) -> C1bebnegR {
        C1bebnegR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bebany(&self) -> C1bebanyR {
        C1bebanyR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becpos(&self) -> C1becposR {
        C1becposR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becneg(&self) -> C1becnegR {
        C1becnegR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becany(&self) -> C1becanyR {
        C1becanyR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbpos(&self) -> C1becmbposR {
        C1becmbposR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbneg(&self) -> C1becmbnegR {
        C1becmbnegR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbany(&self) -> C1becmbanyR {
        C1becmbanyR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bebloaded(&self) -> C1bebloadedR {
        C1bebloadedR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi0(&self) -> Gpi0R {
        Gpi0R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi1(&self) -> Gpi1R {
        Gpi1R::new(((self.bits >> 15) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt2::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evt2Spec;
impl crate::RegisterSpec for Evt2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evt2::R`](R) reader structure"]
impl crate::Readable for Evt2Spec {}
#[doc = "`reset()` method sets EVT2 to value 0"]
impl crate::Resettable for Evt2Spec {
    const RESET_VALUE: u32 = 0;
}
