#[doc = "Register `PHASTA_MDMFSTA` reader"]
pub type R = crate::R<PhastaMdmfstaSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txready {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Txready> for bool {
    #[inline(always)]
    fn from(variant: Txready) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXREADY` reader - Internal. Only to be used through TI provided API."]
pub type TxreadyR = crate::BitReader<Txready>;
impl TxreadyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txready {
        match self.bits {
            true => Txready::One,
            false => Txready::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Txready::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Txready::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxvalid {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Rxvalid> for bool {
    #[inline(always)]
    fn from(variant: Rxvalid) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXVALID` reader - Internal. Only to be used through TI provided API."]
pub type RxvalidR = crate::BitReader<Rxvalid>;
impl RxvalidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxvalid {
        match self.bits {
            true => Rxvalid::One,
            false => Rxvalid::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Rxvalid::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rxvalid::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Unfl> for bool {
    #[inline(always)]
    fn from(variant: Unfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UNFL` reader - Internal. Only to be used through TI provided API."]
pub type UnflR = crate::BitReader<Unfl>;
impl UnflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Unfl {
        match self.bits {
            true => Unfl::One,
            false => Unfl::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Unfl::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Unfl::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Almostempty {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Almostempty> for bool {
    #[inline(always)]
    fn from(variant: Almostempty) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ALMOSTEMPTY` reader - Internal. Only to be used through TI provided API."]
pub type AlmostemptyR = crate::BitReader<Almostempty>;
impl AlmostemptyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Almostempty {
        match self.bits {
            true => Almostempty::One,
            false => Almostempty::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Almostempty::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Almostempty::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Almostfull {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Almostfull> for bool {
    #[inline(always)]
    fn from(variant: Almostfull) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ALMOSTFULL` reader - Internal. Only to be used through TI provided API."]
pub type AlmostfullR = crate::BitReader<Almostfull>;
impl AlmostfullR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Almostfull {
        match self.bits {
            true => Almostfull::One,
            false => Almostfull::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Almostfull::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Almostfull::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ovfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Ovfl> for bool {
    #[inline(always)]
    fn from(variant: Ovfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OVFL` reader - Internal. Only to be used through TI provided API."]
pub type OvflR = crate::BitReader<Ovfl>;
impl OvflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ovfl {
        match self.bits {
            true => Ovfl::One,
            false => Ovfl::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Ovfl::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Ovfl::Zero
    }
}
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
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txready(&self) -> TxreadyR {
        TxreadyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxvalid(&self) -> RxvalidR {
        RxvalidR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn unfl(&self) -> UnflR {
        UnflR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn almostempty(&self) -> AlmostemptyR {
        AlmostemptyR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn almostfull(&self) -> AlmostfullR {
        AlmostfullR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ovfl(&self) -> OvflR {
        OvflR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 16) & 3) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phasta_mdmfsta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PhastaMdmfstaSpec;
impl crate::RegisterSpec for PhastaMdmfstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`phasta_mdmfsta::R`](R) reader structure"]
impl crate::Readable for PhastaMdmfstaSpec {}
#[doc = "`reset()` method sets PHASTA_MDMFSTA to value 0"]
impl crate::Resettable for PhastaMdmfstaSpec {
    const RESET_VALUE: u32 = 0;
}
