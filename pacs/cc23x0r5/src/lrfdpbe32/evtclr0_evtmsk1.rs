#[doc = "Register `EVTCLR0_EVTMSK1` reader"]
pub type R = crate::R<Evtclr0Evtmsk1Spec>;
#[doc = "Register `EVTCLR0_EVTMSK1` writer"]
pub type W = crate::W<Evtclr0Evtmsk1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Pbegpi0::En,
            false => Pbegpi0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbegpi0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbegpi0::Dis
    }
}
#[doc = "Field `PBEGPI0` writer - Internal. Only to be used through TI provided API."]
pub type Pbegpi0W<'a, REG> = crate::BitWriter<'a, REG, Pbegpi0>;
impl<'a, REG> Pbegpi0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi0::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi0::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Pbegpi1::En,
            false => Pbegpi1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbegpi1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbegpi1::Dis
    }
}
#[doc = "Field `PBEGPI1` writer - Internal. Only to be used through TI provided API."]
pub type Pbegpi1W<'a, REG> = crate::BitWriter<'a, REG, Pbegpi1>;
impl<'a, REG> Pbegpi1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi1::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi1::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Pbegpi2::En,
            false => Pbegpi2::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbegpi2::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbegpi2::Dis
    }
}
#[doc = "Field `PBEGPI2` writer - Internal. Only to be used through TI provided API."]
pub type Pbegpi2W<'a, REG> = crate::BitWriter<'a, REG, Pbegpi2>;
impl<'a, REG> Pbegpi2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi2::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi2::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Pbegpi3::En,
            false => Pbegpi3::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbegpi3::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbegpi3::Dis
    }
}
#[doc = "Field `PBEGPI3` writer - Internal. Only to be used through TI provided API."]
pub type Pbegpi3W<'a, REG> = crate::BitWriter<'a, REG, Pbegpi3>;
impl<'a, REG> Pbegpi3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi3::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi3::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi4 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Pbegpi4::En,
            false => Pbegpi4::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbegpi4::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbegpi4::Dis
    }
}
#[doc = "Field `PBEGPI4` writer - Internal. Only to be used through TI provided API."]
pub type Pbegpi4W<'a, REG> = crate::BitWriter<'a, REG, Pbegpi4>;
impl<'a, REG> Pbegpi4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi4::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi4::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Pbegpi5::En,
            false => Pbegpi5::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbegpi5::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbegpi5::Dis
    }
}
#[doc = "Field `PBEGPI5` writer - Internal. Only to be used through TI provided API."]
pub type Pbegpi5W<'a, REG> = crate::BitWriter<'a, REG, Pbegpi5>;
impl<'a, REG> Pbegpi5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi5::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi5::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi6 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Pbegpi6::En,
            false => Pbegpi6::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbegpi6::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbegpi6::Dis
    }
}
#[doc = "Field `PBEGPI6` writer - Internal. Only to be used through TI provided API."]
pub type Pbegpi6W<'a, REG> = crate::BitWriter<'a, REG, Pbegpi6>;
impl<'a, REG> Pbegpi6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi6::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi6::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Pbegpi7::En,
            false => Pbegpi7::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pbegpi7::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pbegpi7::Dis
    }
}
#[doc = "Field `PBEGPI7` writer - Internal. Only to be used through TI provided API."]
pub type Pbegpi7W<'a, REG> = crate::BitWriter<'a, REG, Pbegpi7>;
impl<'a, REG> Pbegpi7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi7::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi7::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmprog {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Mdmprog::En,
            false => Mdmprog::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mdmprog::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mdmprog::Dis
    }
}
#[doc = "Field `MDMPROG` writer - Internal. Only to be used through TI provided API."]
pub type MdmprogW<'a, REG> = crate::BitWriter<'a, REG, Mdmprog>;
impl<'a, REG> MdmprogW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmprog::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmprog::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxwrbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Rxwrbthr::En,
            false => Rxwrbthr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rxwrbthr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rxwrbthr::Dis
    }
}
#[doc = "Field `RXWRBTHR` writer - Internal. Only to be used through TI provided API."]
pub type RxwrbthrW<'a, REG> = crate::BitWriter<'a, REG, Rxwrbthr>;
impl<'a, REG> RxwrbthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rxwrbthr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rxwrbthr::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxrdbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Rxrdbthr::En,
            false => Rxrdbthr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rxrdbthr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rxrdbthr::Dis
    }
}
#[doc = "Field `RXRDBTHR` writer - Internal. Only to be used through TI provided API."]
pub type RxrdbthrW<'a, REG> = crate::BitWriter<'a, REG, Rxrdbthr>;
impl<'a, REG> RxrdbthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rxrdbthr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rxrdbthr::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txwrbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Txwrbthr::En,
            false => Txwrbthr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txwrbthr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txwrbthr::Dis
    }
}
#[doc = "Field `TXWRBTHR` writer - Internal. Only to be used through TI provided API."]
pub type TxwrbthrW<'a, REG> = crate::BitWriter<'a, REG, Txwrbthr>;
impl<'a, REG> TxwrbthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txwrbthr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txwrbthr::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txrdbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Txrdbthr::En,
            false => Txrdbthr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txrdbthr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txrdbthr::Dis
    }
}
#[doc = "Field `TXRDBTHR` writer - Internal. Only to be used through TI provided API."]
pub type TxrdbthrW<'a, REG> = crate::BitWriter<'a, REG, Txrdbthr>;
impl<'a, REG> TxrdbthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txrdbthr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txrdbthr::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbeapi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbeapi> for bool {
    #[inline(always)]
    fn from(variant: Pbeapi) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEAPI` writer - Internal. Only to be used through TI provided API."]
pub type PbeapiW<'a, REG> = crate::BitWriter<'a, REG, Pbeapi>;
impl<'a, REG> PbeapiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbeapi::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbeapi::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Timer0> for bool {
    #[inline(always)]
    fn from(variant: Timer0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMER0` writer - Internal. Only to be used through TI provided API."]
pub type Timer0W<'a, REG> = crate::BitWriter<'a, REG, Timer0>;
impl<'a, REG> Timer0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Timer0::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Timer0::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Timer1> for bool {
    #[inline(always)]
    fn from(variant: Timer1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMER1` writer - Internal. Only to be used through TI provided API."]
pub type Timer1W<'a, REG> = crate::BitWriter<'a, REG, Timer1>;
impl<'a, REG> Timer1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Timer1::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Timer1::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmcmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Mdmcmd> for bool {
    #[inline(always)]
    fn from(variant: Mdmcmd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMCMD` writer - Internal. Only to be used through TI provided API."]
pub type MdmcmdW<'a, REG> = crate::BitWriter<'a, REG, Mdmcmd>;
impl<'a, REG> MdmcmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmd::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmd::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmdat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Mdmdat> for bool {
    #[inline(always)]
    fn from(variant: Mdmdat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMDAT` writer - Internal. Only to be used through TI provided API."]
pub type MdmdatW<'a, REG> = crate::BitWriter<'a, REG, Mdmdat>;
impl<'a, REG> MdmdatW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmdat::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmdat::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfecmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Rfecmd> for bool {
    #[inline(always)]
    fn from(variant: Rfecmd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFECMD` writer - Internal. Only to be used through TI provided API."]
pub type RfecmdW<'a, REG> = crate::BitWriter<'a, REG, Rfecmd>;
impl<'a, REG> RfecmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmd::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmd::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Rfedat> for bool {
    #[inline(always)]
    fn from(variant: Rfedat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFEDAT` writer - Internal. Only to be used through TI provided API."]
pub type RfedatW<'a, REG> = crate::BitWriter<'a, REG, Rfedat>;
impl<'a, REG> RfedatW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Rfedat::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Rfedat::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfemsgbox {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Rfemsgbox> for bool {
    #[inline(always)]
    fn from(variant: Rfemsgbox) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFEMSGBOX` writer - Internal. Only to be used through TI provided API."]
pub type RfemsgboxW<'a, REG> = crate::BitWriter<'a, REG, Rfemsgbox>;
impl<'a, REG> RfemsgboxW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Rfemsgbox::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Rfemsgbox::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmmsgbox {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Mdmmsgbox> for bool {
    #[inline(always)]
    fn from(variant: Mdmmsgbox) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMMSGBOX` writer - Internal. Only to be used through TI provided API."]
pub type MdmmsgboxW<'a, REG> = crate::BitWriter<'a, REG, Mdmmsgbox>;
impl<'a, REG> MdmmsgboxW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmmsgbox::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmmsgbox::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Systcmp0> for bool {
    #[inline(always)]
    fn from(variant: Systcmp0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP0` writer - Internal. Only to be used through TI provided API."]
pub type Systcmp0W<'a, REG> = crate::BitWriter<'a, REG, Systcmp0>;
impl<'a, REG> Systcmp0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp0::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp0::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Systcmp1> for bool {
    #[inline(always)]
    fn from(variant: Systcmp1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP1` writer - Internal. Only to be used through TI provided API."]
pub type Systcmp1W<'a, REG> = crate::BitWriter<'a, REG, Systcmp1>;
impl<'a, REG> Systcmp1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp1::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp1::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Systcmp2> for bool {
    #[inline(always)]
    fn from(variant: Systcmp2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP2` writer - Internal. Only to be used through TI provided API."]
pub type Systcmp2W<'a, REG> = crate::BitWriter<'a, REG, Systcmp2>;
impl<'a, REG> Systcmp2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp2::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Systcmp2::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmfafull {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Mdmfafull> for bool {
    #[inline(always)]
    fn from(variant: Mdmfafull) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMFAFULL` writer - Internal. Only to be used through TI provided API."]
pub type MdmfafullW<'a, REG> = crate::BitWriter<'a, REG, Mdmfafull>;
impl<'a, REG> MdmfafullW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmfafull::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmfafull::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifoerr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Fifoerr> for bool {
    #[inline(always)]
    fn from(variant: Fifoerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFOERR` writer - Internal. Only to be used through TI provided API."]
pub type FifoerrW<'a, REG> = crate::BitWriter<'a, REG, Fifoerr>;
impl<'a, REG> FifoerrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Fifoerr::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Fifoerr::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rstop {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<S2rstop> for bool {
    #[inline(always)]
    fn from(variant: S2rstop) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S2RSTOP` writer - Internal. Only to be used through TI provided API."]
pub type S2rstopW<'a, REG> = crate::BitWriter<'a, REG, S2rstop>;
impl<'a, REG> S2rstopW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(S2rstop::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(S2rstop::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmfaempty {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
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
            true => Mdmfaempty::Clear,
            false => Mdmfaempty::Retain,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clear(&self) -> bool {
        *self == Mdmfaempty::Clear
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_retain(&self) -> bool {
        *self == Mdmfaempty::Retain
    }
}
#[doc = "Field `MDMFAEMPTY` writer - Internal. Only to be used through TI provided API."]
pub type MdmfaemptyW<'a, REG> = crate::BitWriter<'a, REG, Mdmfaempty>;
impl<'a, REG> MdmfaemptyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmfaempty::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmfaempty::Retain)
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
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmfaempty(&self) -> MdmfaemptyR {
        MdmfaemptyR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi0(&mut self) -> Pbegpi0W<Evtclr0Evtmsk1Spec> {
        Pbegpi0W::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi1(&mut self) -> Pbegpi1W<Evtclr0Evtmsk1Spec> {
        Pbegpi1W::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi2(&mut self) -> Pbegpi2W<Evtclr0Evtmsk1Spec> {
        Pbegpi2W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi3(&mut self) -> Pbegpi3W<Evtclr0Evtmsk1Spec> {
        Pbegpi3W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi4(&mut self) -> Pbegpi4W<Evtclr0Evtmsk1Spec> {
        Pbegpi4W::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi5(&mut self) -> Pbegpi5W<Evtclr0Evtmsk1Spec> {
        Pbegpi5W::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi6(&mut self) -> Pbegpi6W<Evtclr0Evtmsk1Spec> {
        Pbegpi6W::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi7(&mut self) -> Pbegpi7W<Evtclr0Evtmsk1Spec> {
        Pbegpi7W::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmprog(&mut self) -> MdmprogW<Evtclr0Evtmsk1Spec> {
        MdmprogW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxwrbthr(&mut self) -> RxwrbthrW<Evtclr0Evtmsk1Spec> {
        RxwrbthrW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxrdbthr(&mut self) -> RxrdbthrW<Evtclr0Evtmsk1Spec> {
        RxrdbthrW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txwrbthr(&mut self) -> TxwrbthrW<Evtclr0Evtmsk1Spec> {
        TxwrbthrW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txrdbthr(&mut self) -> TxrdbthrW<Evtclr0Evtmsk1Spec> {
        TxrdbthrW::new(self, 12)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbeapi(&mut self) -> PbeapiW<Evtclr0Evtmsk1Spec> {
        PbeapiW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timer0(&mut self) -> Timer0W<Evtclr0Evtmsk1Spec> {
        Timer0W::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timer1(&mut self) -> Timer1W<Evtclr0Evtmsk1Spec> {
        Timer1W::new(self, 18)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmcmd(&mut self) -> MdmcmdW<Evtclr0Evtmsk1Spec> {
        MdmcmdW::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmdat(&mut self) -> MdmdatW<Evtclr0Evtmsk1Spec> {
        MdmdatW::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfecmd(&mut self) -> RfecmdW<Evtclr0Evtmsk1Spec> {
        RfecmdW::new(self, 21)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfedat(&mut self) -> RfedatW<Evtclr0Evtmsk1Spec> {
        RfedatW::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfemsgbox(&mut self) -> RfemsgboxW<Evtclr0Evtmsk1Spec> {
        RfemsgboxW::new(self, 23)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmmsgbox(&mut self) -> MdmmsgboxW<Evtclr0Evtmsk1Spec> {
        MdmmsgboxW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcmp0(&mut self) -> Systcmp0W<Evtclr0Evtmsk1Spec> {
        Systcmp0W::new(self, 25)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcmp1(&mut self) -> Systcmp1W<Evtclr0Evtmsk1Spec> {
        Systcmp1W::new(self, 26)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcmp2(&mut self) -> Systcmp2W<Evtclr0Evtmsk1Spec> {
        Systcmp2W::new(self, 27)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmfafull(&mut self) -> MdmfafullW<Evtclr0Evtmsk1Spec> {
        MdmfafullW::new(self, 28)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fifoerr(&mut self) -> FifoerrW<Evtclr0Evtmsk1Spec> {
        FifoerrW::new(self, 29)
    }
    #[doc = "Bit 30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s2rstop(&mut self) -> S2rstopW<Evtclr0Evtmsk1Spec> {
        S2rstopW::new(self, 30)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmfaempty(&mut self) -> MdmfaemptyW<Evtclr0Evtmsk1Spec> {
        MdmfaemptyW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtclr0_evtmsk1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr0_evtmsk1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtclr0Evtmsk1Spec;
impl crate::RegisterSpec for Evtclr0Evtmsk1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtclr0_evtmsk1::R`](R) reader structure"]
impl crate::Readable for Evtclr0Evtmsk1Spec {}
#[doc = "`write(|w| ..)` method takes [`evtclr0_evtmsk1::W`](W) writer structure"]
impl crate::Writable for Evtclr0Evtmsk1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTCLR0_EVTMSK1 to value 0"]
impl crate::Resettable for Evtclr0Evtmsk1Spec {
    const RESET_VALUE: u32 = 0;
}
