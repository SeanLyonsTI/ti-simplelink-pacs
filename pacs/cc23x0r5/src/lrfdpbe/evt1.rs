#[doc = "Register `EVT1` reader"]
pub type R = crate::R<Evt1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pbegpi0> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEGPI0` reader - Internal. Only to be used through TI provided API."]
pub type Pbegpi0R = crate::BitReader<Pbegpi0>;
impl Pbegpi0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbegpi0 {
        match self.bits {
            true => Pbegpi0::One,
            false => Pbegpi0::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbegpi0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbegpi0::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pbegpi1> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEGPI1` reader - Internal. Only to be used through TI provided API."]
pub type Pbegpi1R = crate::BitReader<Pbegpi1>;
impl Pbegpi1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbegpi1 {
        match self.bits {
            true => Pbegpi1::One,
            false => Pbegpi1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbegpi1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbegpi1::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pbegpi2> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEGPI2` reader - Internal. Only to be used through TI provided API."]
pub type Pbegpi2R = crate::BitReader<Pbegpi2>;
impl Pbegpi2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbegpi2 {
        match self.bits {
            true => Pbegpi2::One,
            false => Pbegpi2::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbegpi2::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbegpi2::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pbegpi3> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEGPI3` reader - Internal. Only to be used through TI provided API."]
pub type Pbegpi3R = crate::BitReader<Pbegpi3>;
impl Pbegpi3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbegpi3 {
        match self.bits {
            true => Pbegpi3::One,
            false => Pbegpi3::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbegpi3::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbegpi3::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi4 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pbegpi4> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi4) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEGPI4` reader - Internal. Only to be used through TI provided API."]
pub type Pbegpi4R = crate::BitReader<Pbegpi4>;
impl Pbegpi4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbegpi4 {
        match self.bits {
            true => Pbegpi4::One,
            false => Pbegpi4::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbegpi4::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbegpi4::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pbegpi5> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi5) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEGPI5` reader - Internal. Only to be used through TI provided API."]
pub type Pbegpi5R = crate::BitReader<Pbegpi5>;
impl Pbegpi5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbegpi5 {
        match self.bits {
            true => Pbegpi5::One,
            false => Pbegpi5::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbegpi5::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbegpi5::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi6 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pbegpi6> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi6) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEGPI6` reader - Internal. Only to be used through TI provided API."]
pub type Pbegpi6R = crate::BitReader<Pbegpi6>;
impl Pbegpi6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbegpi6 {
        match self.bits {
            true => Pbegpi6::One,
            false => Pbegpi6::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbegpi6::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbegpi6::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pbegpi7> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEGPI7` reader - Internal. Only to be used through TI provided API."]
pub type Pbegpi7R = crate::BitReader<Pbegpi7>;
impl Pbegpi7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbegpi7 {
        match self.bits {
            true => Pbegpi7::One,
            false => Pbegpi7::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbegpi7::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbegpi7::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmprog {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Mdmprog> for bool {
    #[inline(always)]
    fn from(variant: Mdmprog) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMPROG` reader - Internal. Only to be used through TI provided API."]
pub type MdmprogR = crate::BitReader<Mdmprog>;
impl MdmprogR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmprog {
        match self.bits {
            true => Mdmprog::One,
            false => Mdmprog::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Mdmprog::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Mdmprog::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxwrbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Met = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Below = 0,
}
impl From<Rxwrbthr> for bool {
    #[inline(always)]
    fn from(variant: Rxwrbthr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXWRBTHR` reader - Internal. Only to be used through TI provided API."]
pub type RxwrbthrR = crate::BitReader<Rxwrbthr>;
impl RxwrbthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxwrbthr {
        match self.bits {
            true => Rxwrbthr::Met,
            false => Rxwrbthr::Below,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_met(&self) -> bool {
        *self == Rxwrbthr::Met
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_below(&self) -> bool {
        *self == Rxwrbthr::Below
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxrdbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Met = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Below = 0,
}
impl From<Rxrdbthr> for bool {
    #[inline(always)]
    fn from(variant: Rxrdbthr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXRDBTHR` reader - Internal. Only to be used through TI provided API."]
pub type RxrdbthrR = crate::BitReader<Rxrdbthr>;
impl RxrdbthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxrdbthr {
        match self.bits {
            true => Rxrdbthr::Met,
            false => Rxrdbthr::Below,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_met(&self) -> bool {
        *self == Rxrdbthr::Met
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_below(&self) -> bool {
        *self == Rxrdbthr::Below
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txwrbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Met = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Below = 0,
}
impl From<Txwrbthr> for bool {
    #[inline(always)]
    fn from(variant: Txwrbthr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXWRBTHR` reader - Internal. Only to be used through TI provided API."]
pub type TxwrbthrR = crate::BitReader<Txwrbthr>;
impl TxwrbthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txwrbthr {
        match self.bits {
            true => Txwrbthr::Met,
            false => Txwrbthr::Below,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_met(&self) -> bool {
        *self == Txwrbthr::Met
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_below(&self) -> bool {
        *self == Txwrbthr::Below
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txrdbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Met = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Below = 0,
}
impl From<Txrdbthr> for bool {
    #[inline(always)]
    fn from(variant: Txrdbthr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXRDBTHR` reader - Internal. Only to be used through TI provided API."]
pub type TxrdbthrR = crate::BitReader<Txrdbthr>;
impl TxrdbthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txrdbthr {
        match self.bits {
            true => Txrdbthr::Met,
            false => Txrdbthr::Below,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_met(&self) -> bool {
        *self == Txrdbthr::Met
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_below(&self) -> bool {
        *self == Txrdbthr::Below
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbegpi0(&self) -> Pbegpi0R {
        Pbegpi0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbegpi1(&self) -> Pbegpi1R {
        Pbegpi1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbegpi2(&self) -> Pbegpi2R {
        Pbegpi2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbegpi3(&self) -> Pbegpi3R {
        Pbegpi3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbegpi4(&self) -> Pbegpi4R {
        Pbegpi4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbegpi5(&self) -> Pbegpi5R {
        Pbegpi5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbegpi6(&self) -> Pbegpi6R {
        Pbegpi6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbegpi7(&self) -> Pbegpi7R {
        Pbegpi7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmprog(&self) -> MdmprogR {
        MdmprogR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxwrbthr(&self) -> RxwrbthrR {
        RxwrbthrR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxrdbthr(&self) -> RxrdbthrR {
        RxrdbthrR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txwrbthr(&self) -> TxwrbthrR {
        TxwrbthrR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txrdbthr(&self) -> TxrdbthrR {
        TxrdbthrR::new(((self.bits >> 12) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evt1Spec;
impl crate::RegisterSpec for Evt1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evt1::R`](R) reader structure"]
impl crate::Readable for Evt1Spec {}
#[doc = "`reset()` method sets EVT1 to value 0"]
impl crate::Resettable for Evt1Spec {
    const RESET_VALUE: u32 = 0;
}
