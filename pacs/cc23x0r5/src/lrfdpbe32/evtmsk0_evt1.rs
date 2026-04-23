#[doc = "Register `EVTMSK0_EVT1` reader"]
pub type R = crate::R<Evtmsk0Evt1Spec>;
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
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbeapi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pbeapi> for bool {
    #[inline(always)]
    fn from(variant: Pbeapi) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEAPI` reader - Internal. Only to be used through TI provided API."]
pub type PbeapiR = crate::BitReader<Pbeapi>;
impl PbeapiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbeapi {
        match self.bits {
            true => Pbeapi::En,
            false => Pbeapi::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbeapi::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbeapi::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Timer0> for bool {
    #[inline(always)]
    fn from(variant: Timer0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMER0` reader - Internal. Only to be used through TI provided API."]
pub type Timer0R = crate::BitReader<Timer0>;
impl Timer0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timer0 {
        match self.bits {
            true => Timer0::En,
            false => Timer0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Timer0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Timer0::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Timer1> for bool {
    #[inline(always)]
    fn from(variant: Timer1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMER1` reader - Internal. Only to be used through TI provided API."]
pub type Timer1R = crate::BitReader<Timer1>;
impl Timer1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timer1 {
        match self.bits {
            true => Timer1::En,
            false => Timer1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Timer1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Timer1::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmcmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mdmcmd> for bool {
    #[inline(always)]
    fn from(variant: Mdmcmd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMCMD` reader - Internal. Only to be used through TI provided API."]
pub type MdmcmdR = crate::BitReader<Mdmcmd>;
impl MdmcmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmcmd {
        match self.bits {
            true => Mdmcmd::En,
            false => Mdmcmd::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mdmcmd::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mdmcmd::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmdat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mdmdat> for bool {
    #[inline(always)]
    fn from(variant: Mdmdat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMDAT` reader - Internal. Only to be used through TI provided API."]
pub type MdmdatR = crate::BitReader<Mdmdat>;
impl MdmdatR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmdat {
        match self.bits {
            true => Mdmdat::En,
            false => Mdmdat::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mdmdat::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mdmdat::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfecmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rfecmd> for bool {
    #[inline(always)]
    fn from(variant: Rfecmd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFECMD` reader - Internal. Only to be used through TI provided API."]
pub type RfecmdR = crate::BitReader<Rfecmd>;
impl RfecmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rfecmd {
        match self.bits {
            true => Rfecmd::En,
            false => Rfecmd::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rfecmd::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rfecmd::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rfedat> for bool {
    #[inline(always)]
    fn from(variant: Rfedat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFEDAT` reader - Internal. Only to be used through TI provided API."]
pub type RfedatR = crate::BitReader<Rfedat>;
impl RfedatR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rfedat {
        match self.bits {
            true => Rfedat::En,
            false => Rfedat::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rfedat::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rfedat::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfemsgbox {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rfemsgbox> for bool {
    #[inline(always)]
    fn from(variant: Rfemsgbox) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFEMSGBOX` reader - Internal. Only to be used through TI provided API."]
pub type RfemsgboxR = crate::BitReader<Rfemsgbox>;
impl RfemsgboxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rfemsgbox {
        match self.bits {
            true => Rfemsgbox::En,
            false => Rfemsgbox::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rfemsgbox::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rfemsgbox::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmmsgbox {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mdmmsgbox> for bool {
    #[inline(always)]
    fn from(variant: Mdmmsgbox) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMMSGBOX` reader - Internal. Only to be used through TI provided API."]
pub type MdmmsgboxR = crate::BitReader<Mdmmsgbox>;
impl MdmmsgboxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmmsgbox {
        match self.bits {
            true => Mdmmsgbox::En,
            false => Mdmmsgbox::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mdmmsgbox::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mdmmsgbox::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Systcmp0> for bool {
    #[inline(always)]
    fn from(variant: Systcmp0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP0` reader - Internal. Only to be used through TI provided API."]
pub type Systcmp0R = crate::BitReader<Systcmp0>;
impl Systcmp0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systcmp0 {
        match self.bits {
            true => Systcmp0::En,
            false => Systcmp0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Systcmp0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Systcmp0::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Systcmp1> for bool {
    #[inline(always)]
    fn from(variant: Systcmp1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP1` reader - Internal. Only to be used through TI provided API."]
pub type Systcmp1R = crate::BitReader<Systcmp1>;
impl Systcmp1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systcmp1 {
        match self.bits {
            true => Systcmp1::En,
            false => Systcmp1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Systcmp1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Systcmp1::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Systcmp2> for bool {
    #[inline(always)]
    fn from(variant: Systcmp2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP2` reader - Internal. Only to be used through TI provided API."]
pub type Systcmp2R = crate::BitReader<Systcmp2>;
impl Systcmp2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systcmp2 {
        match self.bits {
            true => Systcmp2::En,
            false => Systcmp2::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Systcmp2::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Systcmp2::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmfafull {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mdmfafull> for bool {
    #[inline(always)]
    fn from(variant: Mdmfafull) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMFAFULL` reader - Internal. Only to be used through TI provided API."]
pub type MdmfafullR = crate::BitReader<Mdmfafull>;
impl MdmfafullR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmfafull {
        match self.bits {
            true => Mdmfafull::En,
            false => Mdmfafull::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mdmfafull::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mdmfafull::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifoerr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fifoerr> for bool {
    #[inline(always)]
    fn from(variant: Fifoerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFOERR` reader - Internal. Only to be used through TI provided API."]
pub type FifoerrR = crate::BitReader<Fifoerr>;
impl FifoerrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fifoerr {
        match self.bits {
            true => Fifoerr::En,
            false => Fifoerr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fifoerr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fifoerr::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rstop {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<S2rstop> for bool {
    #[inline(always)]
    fn from(variant: S2rstop) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S2RSTOP` reader - Internal. Only to be used through TI provided API."]
pub type S2rstopR = crate::BitReader<S2rstop>;
impl S2rstopR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> S2rstop {
        match self.bits {
            true => S2rstop::En,
            false => S2rstop::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == S2rstop::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == S2rstop::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmfaempty {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mdmfaempty> for bool {
    #[inline(always)]
    fn from(variant: Mdmfaempty) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMFAEMPTY` reader - Internal. Only to be used through TI provided API."]
pub type MdmfaemptyR = crate::BitReader<Mdmfaempty>;
impl MdmfaemptyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmfaempty {
        match self.bits {
            true => Mdmfaempty::En,
            false => Mdmfaempty::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mdmfaempty::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mdmfaempty::Dis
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
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbeapi(&self) -> PbeapiR {
        PbeapiR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timer0(&self) -> Timer0R {
        Timer0R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timer1(&self) -> Timer1R {
        Timer1R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmcmd(&self) -> MdmcmdR {
        MdmcmdR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmdat(&self) -> MdmdatR {
        MdmdatR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfecmd(&self) -> RfecmdR {
        RfecmdR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfedat(&self) -> RfedatR {
        RfedatR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfemsgbox(&self) -> RfemsgboxR {
        RfemsgboxR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmmsgbox(&self) -> MdmmsgboxR {
        MdmmsgboxR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systcmp0(&self) -> Systcmp0R {
        Systcmp0R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systcmp1(&self) -> Systcmp1R {
        Systcmp1R::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systcmp2(&self) -> Systcmp2R {
        Systcmp2R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmfafull(&self) -> MdmfafullR {
        MdmfafullR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifoerr(&self) -> FifoerrR {
        FifoerrR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s2rstop(&self) -> S2rstopR {
        S2rstopR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmfaempty(&self) -> MdmfaemptyR {
        MdmfaemptyR::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk0_evt1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtmsk0Evt1Spec;
impl crate::RegisterSpec for Evtmsk0Evt1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtmsk0_evt1::R`](R) reader structure"]
impl crate::Readable for Evtmsk0Evt1Spec {}
#[doc = "`reset()` method sets EVTMSK0_EVT1 to value 0"]
impl crate::Resettable for Evtmsk0Evt1Spec {
    const RESET_VALUE: u32 = 0;
}
