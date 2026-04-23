#[doc = "Register `DIVCTL_ANAISOCTL` reader"]
pub type R = crate::R<DivctlAnaisoctlSpec>;
#[doc = "Register `DIVCTL_ANAISOCTL` writer"]
pub type W = crate::W<DivctlAnaisoctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Div2mtdciso {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Isolate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Connect = 0,
}
impl From<Div2mtdciso> for bool {
    #[inline(always)]
    fn from(variant: Div2mtdciso) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIV2MTDCISO` reader - Internal. Only to be used through TI provided API."]
pub type Div2mtdcisoR = crate::BitReader<Div2mtdciso>;
impl Div2mtdcisoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Div2mtdciso {
        match self.bits {
            true => Div2mtdciso::Isolate,
            false => Div2mtdciso::Connect,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_isolate(&self) -> bool {
        *self == Div2mtdciso::Isolate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_connect(&self) -> bool {
        *self == Div2mtdciso::Connect
    }
}
#[doc = "Field `DIV2MTDCISO` writer - Internal. Only to be used through TI provided API."]
pub type Div2mtdcisoW<'a, REG> = crate::BitWriter<'a, REG, Div2mtdciso>;
impl<'a, REG> Div2mtdcisoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn isolate(self) -> &'a mut crate::W<REG> {
        self.variant(Div2mtdciso::Isolate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn connect(self) -> &'a mut crate::W<REG> {
        self.variant(Div2mtdciso::Connect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mtdc2svtiso {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Isolate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Connect = 0,
}
impl From<Mtdc2svtiso> for bool {
    #[inline(always)]
    fn from(variant: Mtdc2svtiso) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MTDC2SVTISO` reader - Internal. Only to be used through TI provided API."]
pub type Mtdc2svtisoR = crate::BitReader<Mtdc2svtiso>;
impl Mtdc2svtisoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mtdc2svtiso {
        match self.bits {
            true => Mtdc2svtiso::Isolate,
            false => Mtdc2svtiso::Connect,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_isolate(&self) -> bool {
        *self == Mtdc2svtiso::Isolate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_connect(&self) -> bool {
        *self == Mtdc2svtiso::Connect
    }
}
#[doc = "Field `MTDC2SVTISO` writer - Internal. Only to be used through TI provided API."]
pub type Mtdc2svtisoW<'a, REG> = crate::BitWriter<'a, REG, Mtdc2svtiso>;
impl<'a, REG> Mtdc2svtisoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn isolate(self) -> &'a mut crate::W<REG> {
        self.variant(Mtdc2svtiso::Isolate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn connect(self) -> &'a mut crate::W<REG> {
        self.variant(Mtdc2svtiso::Connect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Div2ifadciso {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Isolate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Connect = 0,
}
impl From<Div2ifadciso> for bool {
    #[inline(always)]
    fn from(variant: Div2ifadciso) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIV2IFADCISO` reader - Internal. Only to be used through TI provided API."]
pub type Div2ifadcisoR = crate::BitReader<Div2ifadciso>;
impl Div2ifadcisoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Div2ifadciso {
        match self.bits {
            true => Div2ifadciso::Isolate,
            false => Div2ifadciso::Connect,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_isolate(&self) -> bool {
        *self == Div2ifadciso::Isolate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_connect(&self) -> bool {
        *self == Div2ifadciso::Connect
    }
}
#[doc = "Field `DIV2IFADCISO` writer - Internal. Only to be used through TI provided API."]
pub type Div2ifadcisoW<'a, REG> = crate::BitWriter<'a, REG, Div2ifadciso>;
impl<'a, REG> Div2ifadcisoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn isolate(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ifadciso::Isolate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn connect(self) -> &'a mut crate::W<REG> {
        self.variant(Div2ifadciso::Connect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ifadc2svtiso {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Isolate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Connect = 0,
}
impl From<Ifadc2svtiso> for bool {
    #[inline(always)]
    fn from(variant: Ifadc2svtiso) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IFADC2SVTISO` reader - Internal. Only to be used through TI provided API."]
pub type Ifadc2svtisoR = crate::BitReader<Ifadc2svtiso>;
impl Ifadc2svtisoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ifadc2svtiso {
        match self.bits {
            true => Ifadc2svtiso::Isolate,
            false => Ifadc2svtiso::Connect,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_isolate(&self) -> bool {
        *self == Ifadc2svtiso::Isolate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_connect(&self) -> bool {
        *self == Ifadc2svtiso::Connect
    }
}
#[doc = "Field `IFADC2SVTISO` writer - Internal. Only to be used through TI provided API."]
pub type Ifadc2svtisoW<'a, REG> = crate::BitWriter<'a, REG, Ifadc2svtiso>;
impl<'a, REG> Ifadc2svtisoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn isolate(self) -> &'a mut crate::W<REG> {
        self.variant(Ifadc2svtiso::Isolate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn connect(self) -> &'a mut crate::W<REG> {
        self.variant(Ifadc2svtiso::Connect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adcdigrstn {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Active = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Reset = 0,
}
impl From<Adcdigrstn> for bool {
    #[inline(always)]
    fn from(variant: Adcdigrstn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADCDIGRSTN` reader - Internal. Only to be used through TI provided API."]
pub type AdcdigrstnR = crate::BitReader<Adcdigrstn>;
impl AdcdigrstnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adcdigrstn {
        match self.bits {
            true => Adcdigrstn::Active,
            false => Adcdigrstn::Reset,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_active(&self) -> bool {
        *self == Adcdigrstn::Active
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reset(&self) -> bool {
        *self == Adcdigrstn::Reset
    }
}
#[doc = "Field `ADCDIGRSTN` writer - Internal. Only to be used through TI provided API."]
pub type AdcdigrstnW<'a, REG> = crate::BitWriter<'a, REG, Adcdigrstn>;
impl<'a, REG> AdcdigrstnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn active(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdigrstn::Active)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdigrstn::Reset)
    }
}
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
    pub fn div2mtdciso(&self) -> Div2mtdcisoR {
        Div2mtdcisoR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mtdc2svtiso(&self) -> Mtdc2svtisoR {
        Mtdc2svtisoR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2ifadciso(&self) -> Div2ifadcisoR {
        Div2ifadcisoR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifadc2svtiso(&self) -> Ifadc2svtisoR {
        Ifadc2svtisoR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcdigrstn(&self) -> AdcdigrstnR {
        AdcdigrstnR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare1(&self) -> Spare1R {
        Spare1R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxph0div(&self) -> Rxph0divR {
        Rxph0divR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxph90div(&self) -> Rxph90divR {
        Rxph90divR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txph0div(&self) -> Txph0divR {
        Txph0divR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txph180div(&self) -> Txph180divR {
        Txph180divR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txph020dbmdiv(&self) -> Txph020dbmdivR {
        Txph020dbmdivR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txph18020dbmdiv(&self) -> Txph18020dbmdivR {
        Txph18020dbmdivR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ensynth(&self) -> EnsynthR {
        EnsynthR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcdiv(&self) -> AdcdivR {
        AdcdivR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s1g20dbmmux(&self) -> S1g20dbmmuxR {
        S1g20dbmmuxR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare11(&self) -> Spare11R {
        Spare11R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2ph90(&self) -> Div2ph90R {
        Div2ph90R::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2ph270(&self) -> Div2ph270R {
        Div2ph270R::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2ph0(&self) -> Div2ph0R {
        Div2ph0R::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2ph180(&self) -> Div2ph180R {
        Div2ph180R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2mtdciso(&mut self) -> Div2mtdcisoW<DivctlAnaisoctlSpec> {
        Div2mtdcisoW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mtdc2svtiso(&mut self) -> Mtdc2svtisoW<DivctlAnaisoctlSpec> {
        Mtdc2svtisoW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2ifadciso(&mut self) -> Div2ifadcisoW<DivctlAnaisoctlSpec> {
        Div2ifadcisoW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifadc2svtiso(&mut self) -> Ifadc2svtisoW<DivctlAnaisoctlSpec> {
        Ifadc2svtisoW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adcdigrstn(&mut self) -> AdcdigrstnW<DivctlAnaisoctlSpec> {
        AdcdigrstnW::new(self, 4)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<DivctlAnaisoctlSpec> {
        EnW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare1(&mut self) -> Spare1W<DivctlAnaisoctlSpec> {
        Spare1W::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxph0div(&mut self) -> Rxph0divW<DivctlAnaisoctlSpec> {
        Rxph0divW::new(self, 18)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxph90div(&mut self) -> Rxph90divW<DivctlAnaisoctlSpec> {
        Rxph90divW::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txph0div(&mut self) -> Txph0divW<DivctlAnaisoctlSpec> {
        Txph0divW::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txph180div(&mut self) -> Txph180divW<DivctlAnaisoctlSpec> {
        Txph180divW::new(self, 21)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txph020dbmdiv(&mut self) -> Txph020dbmdivW<DivctlAnaisoctlSpec> {
        Txph020dbmdivW::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txph18020dbmdiv(&mut self) -> Txph18020dbmdivW<DivctlAnaisoctlSpec> {
        Txph18020dbmdivW::new(self, 23)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ensynth(&mut self) -> EnsynthW<DivctlAnaisoctlSpec> {
        EnsynthW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adcdiv(&mut self) -> AdcdivW<DivctlAnaisoctlSpec> {
        AdcdivW::new(self, 25)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s1g20dbmmux(&mut self) -> S1g20dbmmuxW<DivctlAnaisoctlSpec> {
        S1g20dbmmuxW::new(self, 26)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare11(&mut self) -> Spare11W<DivctlAnaisoctlSpec> {
        Spare11W::new(self, 27)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2ph90(&mut self) -> Div2ph90W<DivctlAnaisoctlSpec> {
        Div2ph90W::new(self, 28)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2ph270(&mut self) -> Div2ph270W<DivctlAnaisoctlSpec> {
        Div2ph270W::new(self, 29)
    }
    #[doc = "Bit 30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2ph0(&mut self) -> Div2ph0W<DivctlAnaisoctlSpec> {
        Div2ph0W::new(self, 30)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn div2ph180(&mut self) -> Div2ph180W<DivctlAnaisoctlSpec> {
        Div2ph180W::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divctl_anaisoctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`divctl_anaisoctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DivctlAnaisoctlSpec;
impl crate::RegisterSpec for DivctlAnaisoctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`divctl_anaisoctl::R`](R) reader structure"]
impl crate::Readable for DivctlAnaisoctlSpec {}
#[doc = "`write(|w| ..)` method takes [`divctl_anaisoctl::W`](W) writer structure"]
impl crate::Writable for DivctlAnaisoctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DIVCTL_ANAISOCTL to value 0x0f"]
impl crate::Resettable for DivctlAnaisoctlSpec {
    const RESET_VALUE: u32 = 0x0f;
}
