#[doc = "Register `DIVCTL` reader"]
pub type R = crate::R<DivctlSpec>;
#[doc = "Register `DIVCTL` writer"]
pub type W = crate::W<DivctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum En {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<En> for bool {
    #[inline(always)]
    fn from(variant: En) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EN` reader - Internal. Only to be used through TI provided API."]
pub type EnR = crate::BitReader<En>;
impl EnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> En {
        match self.bits {
            true => En::On,
            false => En::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == En::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == En::Off
    }
}
#[doc = "Field `EN` writer - Internal. Only to be used through TI provided API."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG, En>;
impl<'a, REG> EnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(En::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(En::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spare1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Spare1> for bool {
    #[inline(always)]
    fn from(variant: Spare1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `Spare1` reader - Internal. Only to be used through TI provided API."]
pub type Spare1R = crate::BitReader<Spare1>;
impl Spare1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spare1 {
        match self.bits {
            true => Spare1::One,
            false => Spare1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Spare1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Spare1::Zero
    }
}
#[doc = "Field `Spare1` writer - Internal. Only to be used through TI provided API."]
pub type Spare1W<'a, REG> = crate::BitWriter<'a, REG, Spare1>;
impl<'a, REG> Spare1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Spare1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Spare1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxph0div {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rxph0div> for bool {
    #[inline(always)]
    fn from(variant: Rxph0div) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXPH0DIV` reader - Internal. Only to be used through TI provided API."]
pub type Rxph0divR = crate::BitReader<Rxph0div>;
impl Rxph0divR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxph0div {
        match self.bits {
            true => Rxph0div::En,
            false => Rxph0div::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rxph0div::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rxph0div::Dis
    }
}
#[doc = "Field `RXPH0DIV` writer - Internal. Only to be used through TI provided API."]
pub type Rxph0divW<'a, REG> = crate::BitWriter<'a, REG, Rxph0div>;
impl<'a, REG> Rxph0divW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rxph0div::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rxph0div::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxph90div {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rxph90div> for bool {
    #[inline(always)]
    fn from(variant: Rxph90div) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXPH90DIV` reader - Internal. Only to be used through TI provided API."]
pub type Rxph90divR = crate::BitReader<Rxph90div>;
impl Rxph90divR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxph90div {
        match self.bits {
            true => Rxph90div::En,
            false => Rxph90div::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rxph90div::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rxph90div::Dis
    }
}
#[doc = "Field `RXPH90DIV` writer - Internal. Only to be used through TI provided API."]
pub type Rxph90divW<'a, REG> = crate::BitWriter<'a, REG, Rxph90div>;
impl<'a, REG> Rxph90divW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rxph90div::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rxph90div::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txph0div {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Txph0div> for bool {
    #[inline(always)]
    fn from(variant: Txph0div) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXPH0DIV` reader - Internal. Only to be used through TI provided API."]
pub type Txph0divR = crate::BitReader<Txph0div>;
impl Txph0divR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txph0div {
        match self.bits {
            true => Txph0div::En,
            false => Txph0div::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txph0div::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txph0div::Dis
    }
}
#[doc = "Field `TXPH0DIV` writer - Internal. Only to be used through TI provided API."]
pub type Txph0divW<'a, REG> = crate::BitWriter<'a, REG, Txph0div>;
impl<'a, REG> Txph0divW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txph0div::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txph0div::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txph180div {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Txph180div> for bool {
    #[inline(always)]
    fn from(variant: Txph180div) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXPH180DIV` reader - Internal. Only to be used through TI provided API."]
pub type Txph180divR = crate::BitReader<Txph180div>;
impl Txph180divR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txph180div {
        match self.bits {
            true => Txph180div::En,
            false => Txph180div::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txph180div::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txph180div::Dis
    }
}
#[doc = "Field `TXPH180DIV` writer - Internal. Only to be used through TI provided API."]
pub type Txph180divW<'a, REG> = crate::BitWriter<'a, REG, Txph180div>;
impl<'a, REG> Txph180divW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txph180div::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txph180div::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txph020dbmdiv {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Txph020dbmdiv> for bool {
    #[inline(always)]
    fn from(variant: Txph020dbmdiv) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXPH020DBMDIV` reader - Internal. Only to be used through TI provided API."]
pub type Txph020dbmdivR = crate::BitReader<Txph020dbmdiv>;
impl Txph020dbmdivR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txph020dbmdiv {
        match self.bits {
            true => Txph020dbmdiv::En,
            false => Txph020dbmdiv::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txph020dbmdiv::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txph020dbmdiv::Dis
    }
}
#[doc = "Field `TXPH020DBMDIV` writer - Internal. Only to be used through TI provided API."]
pub type Txph020dbmdivW<'a, REG> = crate::BitWriter<'a, REG, Txph020dbmdiv>;
impl<'a, REG> Txph020dbmdivW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txph020dbmdiv::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txph020dbmdiv::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txph18020dbmdiv {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Txph18020dbmdiv> for bool {
    #[inline(always)]
    fn from(variant: Txph18020dbmdiv) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXPH18020DBMDIV` reader - Internal. Only to be used through TI provided API."]
pub type Txph18020dbmdivR = crate::BitReader<Txph18020dbmdiv>;
impl Txph18020dbmdivR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txph18020dbmdiv {
        match self.bits {
            true => Txph18020dbmdiv::En,
            false => Txph18020dbmdiv::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txph18020dbmdiv::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txph18020dbmdiv::Dis
    }
}
#[doc = "Field `TXPH18020DBMDIV` writer - Internal. Only to be used through TI provided API."]
pub type Txph18020dbmdivW<'a, REG> = crate::BitWriter<'a, REG, Txph18020dbmdiv>;
impl<'a, REG> Txph18020dbmdivW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txph18020dbmdiv::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txph18020dbmdiv::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ensynth {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ensynth> for bool {
    #[inline(always)]
    fn from(variant: Ensynth) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ENSYNTH` reader - Internal. Only to be used through TI provided API."]
pub type EnsynthR = crate::BitReader<Ensynth>;
impl EnsynthR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ensynth {
        match self.bits {
            true => Ensynth::En,
            false => Ensynth::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ensynth::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ensynth::Dis
    }
}
#[doc = "Field `ENSYNTH` writer - Internal. Only to be used through TI provided API."]
pub type EnsynthW<'a, REG> = crate::BitWriter<'a, REG, Ensynth>;
impl<'a, REG> EnsynthW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ensynth::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ensynth::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adcdiv {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Adcdiv> for bool {
    #[inline(always)]
    fn from(variant: Adcdiv) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADCDIV` reader - Internal. Only to be used through TI provided API."]
pub type AdcdivR = crate::BitReader<Adcdiv>;
impl AdcdivR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adcdiv {
        match self.bits {
            true => Adcdiv::En,
            false => Adcdiv::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Adcdiv::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Adcdiv::Dis
    }
}
#[doc = "Field `ADCDIV` writer - Internal. Only to be used through TI provided API."]
pub type AdcdivW<'a, REG> = crate::BitWriter<'a, REG, Adcdiv>;
impl<'a, REG> AdcdivW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdiv::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdiv::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S1g20dbmmux {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Disable = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Enablen = 0,
}
impl From<S1g20dbmmux> for bool {
    #[inline(always)]
    fn from(variant: S1g20dbmmux) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S1G20DBMMUX` reader - Internal. Only to be used through TI provided API."]
pub type S1g20dbmmuxR = crate::BitReader<S1g20dbmmux>;
impl S1g20dbmmuxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> S1g20dbmmux {
        match self.bits {
            true => S1g20dbmmux::Disable,
            false => S1g20dbmmux::Enablen,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == S1g20dbmmux::Disable
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_enablen(&self) -> bool {
        *self == S1g20dbmmux::Enablen
    }
}
#[doc = "Field `S1G20DBMMUX` writer - Internal. Only to be used through TI provided API."]
pub type S1g20dbmmuxW<'a, REG> = crate::BitWriter<'a, REG, S1g20dbmmux>;
impl<'a, REG> S1g20dbmmuxW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(S1g20dbmmux::Disable)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn enablen(self) -> &'a mut crate::W<REG> {
        self.variant(S1g20dbmmux::Enablen)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spare11 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Spare11> for bool {
    #[inline(always)]
    fn from(variant: Spare11) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPARE11` reader - Internal. Only to be used through TI provided API."]
pub type Spare11R = crate::BitReader<Spare11>;
impl Spare11R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spare11 {
        match self.bits {
            true => Spare11::One,
            false => Spare11::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Spare11::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Spare11::Zero
    }
}
#[doc = "Field `SPARE11` writer - Internal. Only to be used through TI provided API."]
pub type Spare11W<'a, REG> = crate::BitWriter<'a, REG, Spare11>;
impl<'a, REG> Spare11W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Spare11::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Spare11::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Div2ph90 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Div2ph90> for bool {
    #[inline(always)]
    fn from(variant: Div2ph90) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIV2PH90` reader - Internal. Only to be used through TI provided API."]
pub type Div2ph90R = crate::BitReader<Div2ph90>;
impl Div2ph90R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Div2ph90 {
        match self.bits {
            true => Div2ph90::En,
            false => Div2ph90::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Div2ph90::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Div2ph90::Dis
    }
}
#[doc = "Field `DIV2PH90` writer - Internal. Only to be used through TI provided API."]
pub type Div2ph90W<'a, REG> = crate::BitWriter<'a, REG, Div2ph90>;
impl<'a, REG> Div2ph90W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ph90::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ph90::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Div2ph270 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Div2ph270> for bool {
    #[inline(always)]
    fn from(variant: Div2ph270) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIV2PH270` reader - Internal. Only to be used through TI provided API."]
pub type Div2ph270R = crate::BitReader<Div2ph270>;
impl Div2ph270R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Div2ph270 {
        match self.bits {
            true => Div2ph270::En,
            false => Div2ph270::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Div2ph270::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Div2ph270::Dis
    }
}
#[doc = "Field `DIV2PH270` writer - Internal. Only to be used through TI provided API."]
pub type Div2ph270W<'a, REG> = crate::BitWriter<'a, REG, Div2ph270>;
impl<'a, REG> Div2ph270W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ph270::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ph270::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Div2ph0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Div2ph0> for bool {
    #[inline(always)]
    fn from(variant: Div2ph0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIV2PH0` reader - Internal. Only to be used through TI provided API."]
pub type Div2ph0R = crate::BitReader<Div2ph0>;
impl Div2ph0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Div2ph0 {
        match self.bits {
            true => Div2ph0::En,
            false => Div2ph0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Div2ph0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Div2ph0::Dis
    }
}
#[doc = "Field `DIV2PH0` writer - Internal. Only to be used through TI provided API."]
pub type Div2ph0W<'a, REG> = crate::BitWriter<'a, REG, Div2ph0>;
impl<'a, REG> Div2ph0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ph0::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ph0::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Div2ph180 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Div2ph180> for bool {
    #[inline(always)]
    fn from(variant: Div2ph180) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIV2PH180` reader - Internal. Only to be used through TI provided API."]
pub type Div2ph180R = crate::BitReader<Div2ph180>;
impl Div2ph180R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Div2ph180 {
        match self.bits {
            true => Div2ph180::En,
            false => Div2ph180::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Div2ph180::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Div2ph180::Dis
    }
}
#[doc = "Field `DIV2PH180` writer - Internal. Only to be used through TI provided API."]
pub type Div2ph180W<'a, REG> = crate::BitWriter<'a, REG, Div2ph180>;
impl<'a, REG> Div2ph180W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ph180::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ph180::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare1(&self) -> Spare1R {
        Spare1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxph0div(&self) -> Rxph0divR {
        Rxph0divR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxph90div(&self) -> Rxph90divR {
        Rxph90divR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txph0div(&self) -> Txph0divR {
        Txph0divR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txph180div(&self) -> Txph180divR {
        Txph180divR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txph020dbmdiv(&self) -> Txph020dbmdivR {
        Txph020dbmdivR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txph18020dbmdiv(&self) -> Txph18020dbmdivR {
        Txph18020dbmdivR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ensynth(&self) -> EnsynthR {
        EnsynthR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcdiv(&self) -> AdcdivR {
        AdcdivR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s1g20dbmmux(&self) -> S1g20dbmmuxR {
        S1g20dbmmuxR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare11(&self) -> Spare11R {
        Spare11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2ph90(&self) -> Div2ph90R {
        Div2ph90R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2ph270(&self) -> Div2ph270R {
        Div2ph270R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2ph0(&self) -> Div2ph0R {
        Div2ph0R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2ph180(&self) -> Div2ph180R {
        Div2ph180R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<DivctlSpec> {
        EnW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare1(&mut self) -> Spare1W<DivctlSpec> {
        Spare1W::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxph0div(&mut self) -> Rxph0divW<DivctlSpec> {
        Rxph0divW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxph90div(&mut self) -> Rxph90divW<DivctlSpec> {
        Rxph90divW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txph0div(&mut self) -> Txph0divW<DivctlSpec> {
        Txph0divW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txph180div(&mut self) -> Txph180divW<DivctlSpec> {
        Txph180divW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txph020dbmdiv(&mut self) -> Txph020dbmdivW<DivctlSpec> {
        Txph020dbmdivW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txph18020dbmdiv(&mut self) -> Txph18020dbmdivW<DivctlSpec> {
        Txph18020dbmdivW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ensynth(&mut self) -> EnsynthW<DivctlSpec> {
        EnsynthW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adcdiv(&mut self) -> AdcdivW<DivctlSpec> {
        AdcdivW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s1g20dbmmux(&mut self) -> S1g20dbmmuxW<DivctlSpec> {
        S1g20dbmmuxW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare11(&mut self) -> Spare11W<DivctlSpec> {
        Spare11W::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2ph90(&mut self) -> Div2ph90W<DivctlSpec> {
        Div2ph90W::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2ph270(&mut self) -> Div2ph270W<DivctlSpec> {
        Div2ph270W::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2ph0(&mut self) -> Div2ph0W<DivctlSpec> {
        Div2ph0W::new(self, 14)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2ph180(&mut self) -> Div2ph180W<DivctlSpec> {
        Div2ph180W::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`divctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DivctlSpec;
impl crate::RegisterSpec for DivctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`divctl::R`](R) reader structure"]
impl crate::Readable for DivctlSpec {}
#[doc = "`write(|w| ..)` method takes [`divctl::W`](W) writer structure"]
impl crate::Writable for DivctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DIVCTL to value 0"]
impl crate::Resettable for DivctlSpec {
    const RESET_VALUE: u32 = 0;
}
