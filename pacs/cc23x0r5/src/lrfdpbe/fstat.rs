#[doc = "Register `FSTAT` reader"]
pub type R = crate::R<FstatSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxfull {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Rxfull> for bool {
    #[inline(always)]
    fn from(variant: Rxfull) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXFULL` reader - Internal. Only to be used through TI provided API."]
pub type RxfullR = crate::BitReader<Rxfull>;
impl RxfullR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxfull {
        match self.bits {
            true => Rxfull::True,
            false => Rxfull::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Rxfull::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Rxfull::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxempty {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Rxempty> for bool {
    #[inline(always)]
    fn from(variant: Rxempty) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXEMPTY` reader - Internal. Only to be used through TI provided API."]
pub type RxemptyR = crate::BitReader<Rxempty>;
impl RxemptyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxempty {
        match self.bits {
            true => Rxempty::True,
            false => Rxempty::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Rxempty::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Rxempty::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxovfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Rxovfl> for bool {
    #[inline(always)]
    fn from(variant: Rxovfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXOVFL` reader - Internal. Only to be used through TI provided API."]
pub type RxovflR = crate::BitReader<Rxovfl>;
impl RxovflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxovfl {
        match self.bits {
            true => Rxovfl::True,
            false => Rxovfl::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Rxovfl::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Rxovfl::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxunfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Rxunfl> for bool {
    #[inline(always)]
    fn from(variant: Rxunfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXUNFL` reader - Internal. Only to be used through TI provided API."]
pub type RxunflR = crate::BitReader<Rxunfl>;
impl RxunflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxunfl {
        match self.bits {
            true => Rxunfl::True,
            false => Rxunfl::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Rxunfl::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Rxunfl::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txfull {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Txfull> for bool {
    #[inline(always)]
    fn from(variant: Txfull) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXFULL` reader - Internal. Only to be used through TI provided API."]
pub type TxfullR = crate::BitReader<Txfull>;
impl TxfullR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txfull {
        match self.bits {
            true => Txfull::True,
            false => Txfull::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Txfull::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Txfull::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txempty {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Txempty> for bool {
    #[inline(always)]
    fn from(variant: Txempty) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXEMPTY` reader - Internal. Only to be used through TI provided API."]
pub type TxemptyR = crate::BitReader<Txempty>;
impl TxemptyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txempty {
        match self.bits {
            true => Txempty::True,
            false => Txempty::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Txempty::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Txempty::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txovfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Txovfl> for bool {
    #[inline(always)]
    fn from(variant: Txovfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXOVFL` reader - Internal. Only to be used through TI provided API."]
pub type TxovflR = crate::BitReader<Txovfl>;
impl TxovflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txovfl {
        match self.bits {
            true => Txovfl::True,
            false => Txovfl::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Txovfl::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Txovfl::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txunfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Txunfl> for bool {
    #[inline(always)]
    fn from(variant: Txunfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXUNFL` reader - Internal. Only to be used through TI provided API."]
pub type TxunflR = crate::BitReader<Txunfl>;
impl TxunflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txunfl {
        match self.bits {
            true => Txunfl::True,
            false => Txunfl::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Txunfl::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Txunfl::False
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfull(&self) -> RxfullR {
        RxfullR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxempty(&self) -> RxemptyR {
        RxemptyR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxovfl(&self) -> RxovflR {
        RxovflR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxunfl(&self) -> RxunflR {
        RxunflR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfull(&self) -> TxfullR {
        TxfullR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txempty(&self) -> TxemptyR {
        TxemptyR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txovfl(&self) -> TxovflR {
        TxovflR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txunfl(&self) -> TxunflR {
        TxunflR::new(((self.bits >> 11) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FstatSpec;
impl crate::RegisterSpec for FstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fstat::R`](R) reader structure"]
impl crate::Readable for FstatSpec {}
#[doc = "`reset()` method sets FSTAT to value 0"]
impl crate::Resettable for FstatSpec {
    const RESET_VALUE: u32 = 0;
}
