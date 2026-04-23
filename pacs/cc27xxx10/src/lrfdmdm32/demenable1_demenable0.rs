#[doc = "Register `DEMENABLE1_DEMENABLE0` reader"]
pub type R = crate::R<Demenable1Demenable0Spec>;
#[doc = "Register `DEMENABLE1_DEMENABLE0` writer"]
pub type W = crate::W<Demenable1Demenable0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmix {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Cmix> for bool {
    #[inline(always)]
    fn from(variant: Cmix) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CMIX` reader - Internal. Only to be used through TI provided API."]
pub type CmixR = crate::BitReader<Cmix>;
impl CmixR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cmix {
        match self.bits {
            true => Cmix::En,
            false => Cmix::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cmix::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cmix::Dis
    }
}
#[doc = "Field `CMIX` writer - Internal. Only to be used through TI provided API."]
pub type CmixW<'a, REG> = crate::BitWriter<'a, REG, Cmix>;
impl<'a, REG> CmixW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Cmix::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Cmix::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Codc> for bool {
    #[inline(always)]
    fn from(variant: Codc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CODC` reader - Internal. Only to be used through TI provided API."]
pub type CodcR = crate::BitReader<Codc>;
impl CodcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Codc {
        match self.bits {
            true => Codc::En,
            false => Codc::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Codc::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Codc::Dis
    }
}
#[doc = "Field `CODC` writer - Internal. Only to be used through TI provided API."]
pub type CodcW<'a, REG> = crate::BitWriter<'a, REG, Codc>;
impl<'a, REG> CodcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Codc::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Codc::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mge0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mge0> for bool {
    #[inline(always)]
    fn from(variant: Mge0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MGE0` reader - Internal. Only to be used through TI provided API."]
pub type Mge0R = crate::BitReader<Mge0>;
impl Mge0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mge0 {
        match self.bits {
            true => Mge0::En,
            false => Mge0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mge0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mge0::Dis
    }
}
#[doc = "Field `MGE0` writer - Internal. Only to be used through TI provided API."]
pub type Mge0W<'a, REG> = crate::BitWriter<'a, REG, Mge0>;
impl<'a, REG> Mge0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mge0::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mge0::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mge1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mge1> for bool {
    #[inline(always)]
    fn from(variant: Mge1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MGE1` reader - Internal. Only to be used through TI provided API."]
pub type Mge1R = crate::BitReader<Mge1>;
impl Mge1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mge1 {
        match self.bits {
            true => Mge1::En,
            false => Mge1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mge1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mge1::Dis
    }
}
#[doc = "Field `MGE1` writer - Internal. Only to be used through TI provided API."]
pub type Mge1W<'a, REG> = crate::BitWriter<'a, REG, Mge1>;
impl<'a, REG> Mge1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mge1::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mge1::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iqmc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Iqmc> for bool {
    #[inline(always)]
    fn from(variant: Iqmc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IQMC` reader - Internal. Only to be used through TI provided API."]
pub type IqmcR = crate::BitReader<Iqmc>;
impl IqmcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Iqmc {
        match self.bits {
            true => Iqmc::En,
            false => Iqmc::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Iqmc::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Iqmc::Dis
    }
}
#[doc = "Field `IQMC` writer - Internal. Only to be used through TI provided API."]
pub type IqmcW<'a, REG> = crate::BitWriter<'a, REG, Iqmc>;
impl<'a, REG> IqmcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Iqmc::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Iqmc::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bdec {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bdec> for bool {
    #[inline(always)]
    fn from(variant: Bdec) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BDEC` reader - Internal. Only to be used through TI provided API."]
pub type BdecR = crate::BitReader<Bdec>;
impl BdecR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bdec {
        match self.bits {
            true => Bdec::En,
            false => Bdec::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bdec::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bdec::Dis
    }
}
#[doc = "Field `BDEC` writer - Internal. Only to be used through TI provided API."]
pub type BdecW<'a, REG> = crate::BitWriter<'a, REG, Bdec>;
impl<'a, REG> BdecW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bdec::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bdec::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chfi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Chfi> for bool {
    #[inline(always)]
    fn from(variant: Chfi) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CHFI` reader - Internal. Only to be used through TI provided API."]
pub type ChfiR = crate::BitReader<Chfi>;
impl ChfiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Chfi {
        match self.bits {
            true => Chfi::En,
            false => Chfi::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Chfi::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Chfi::Dis
    }
}
#[doc = "Field `CHFI` writer - Internal. Only to be used through TI provided API."]
pub type ChfiW<'a, REG> = crate::BitWriter<'a, REG, Chfi>;
impl<'a, REG> ChfiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Chfi::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Chfi::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fidc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fidc> for bool {
    #[inline(always)]
    fn from(variant: Fidc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIDC` reader - Internal. Only to be used through TI provided API."]
pub type FidcR = crate::BitReader<Fidc>;
impl FidcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fidc {
        match self.bits {
            true => Fidc::En,
            false => Fidc::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fidc::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fidc::Dis
    }
}
#[doc = "Field `FIDC` writer - Internal. Only to be used through TI provided API."]
pub type FidcW<'a, REG> = crate::BitWriter<'a, REG, Fidc>;
impl<'a, REG> FidcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fidc::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fidc::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frac {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Frac> for bool {
    #[inline(always)]
    fn from(variant: Frac) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FRAC` reader - Internal. Only to be used through TI provided API."]
pub type FracR = crate::BitReader<Frac>;
impl FracR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Frac {
        match self.bits {
            true => Frac::En,
            false => Frac::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Frac::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Frac::Dis
    }
}
#[doc = "Field `FRAC` writer - Internal. Only to be used through TI provided API."]
pub type FracW<'a, REG> = crate::BitWriter<'a, REG, Frac>;
impl<'a, REG> FracW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Frac::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Frac::Dis)
    }
}
#[doc = "Field `FB2PLL` reader - Internal. Only to be used through TI provided API."]
pub type Fb2pllR = crate::BitReader;
#[doc = "Field `FB2PLL` writer - Internal. Only to be used through TI provided API."]
pub type Fb2pllW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HILBDISC` reader - Internal. Only to be used through TI provided API."]
pub type HilbdiscR = crate::BitReader;
#[doc = "Field `HILBDISC` writer - Internal. Only to be used through TI provided API."]
pub type HilbdiscW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIF2` reader - Internal. Only to be used through TI provided API."]
pub type Pdif2R = crate::BitReader;
#[doc = "Field `PDIF2` writer - Internal. Only to be used through TI provided API."]
pub type Pdif2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SINF` reader - Internal. Only to be used through TI provided API."]
pub type SinfR = crate::BitReader;
#[doc = "Field `SINF` writer - Internal. Only to be used through TI provided API."]
pub type SinfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COHR` reader - Internal. Only to be used through TI provided API."]
pub type CohrR = crate::BitReader;
#[doc = "Field `COHR` writer - Internal. Only to be used through TI provided API."]
pub type CohrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PHASECORR` reader - Internal. Only to be used through TI provided API."]
pub type PhasecorrR = crate::BitReader;
#[doc = "Field `PHASECORR` writer - Internal. Only to be used through TI provided API."]
pub type PhasecorrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dsbu {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Dsbu> for bool {
    #[inline(always)]
    fn from(variant: Dsbu) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DSBU` reader - Internal. Only to be used through TI provided API."]
pub type DsbuR = crate::BitReader<Dsbu>;
impl DsbuR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dsbu {
        match self.bits {
            true => Dsbu::En,
            false => Dsbu::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dsbu::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dsbu::Dis
    }
}
#[doc = "Field `DSBU` writer - Internal. Only to be used through TI provided API."]
pub type DsbuW<'a, REG> = crate::BitWriter<'a, REG, Dsbu>;
impl<'a, REG> DsbuW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbu::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbu::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stim {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Stim> for bool {
    #[inline(always)]
    fn from(variant: Stim) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STIM` reader - Internal. Only to be used through TI provided API."]
pub type StimR = crate::BitReader<Stim>;
impl StimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stim {
        match self.bits {
            true => Stim::En,
            false => Stim::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Stim::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Stim::Dis
    }
}
#[doc = "Field `STIM` writer - Internal. Only to be used through TI provided API."]
pub type StimW<'a, REG> = crate::BitWriter<'a, REG, Stim>;
impl<'a, REG> StimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Stim::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Stim::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum F4ba {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<F4ba> for bool {
    #[inline(always)]
    fn from(variant: F4ba) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `F4BA` reader - Internal. Only to be used through TI provided API."]
pub type F4baR = crate::BitReader<F4ba>;
impl F4baR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> F4ba {
        match self.bits {
            true => F4ba::En,
            false => F4ba::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == F4ba::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == F4ba::Dis
    }
}
#[doc = "Field `F4BA` writer - Internal. Only to be used through TI provided API."]
pub type F4baW<'a, REG> = crate::BitWriter<'a, REG, F4ba>;
impl<'a, REG> F4baW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(F4ba::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(F4ba::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lqie {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Lqie> for bool {
    #[inline(always)]
    fn from(variant: Lqie) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LQIE` reader - Internal. Only to be used through TI provided API."]
pub type LqieR = crate::BitReader<Lqie>;
impl LqieR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lqie {
        match self.bits {
            true => Lqie::En,
            false => Lqie::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lqie::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lqie::Dis
    }
}
#[doc = "Field `LQIE` writer - Internal. Only to be used through TI provided API."]
pub type LqieW<'a, REG> = crate::BitWriter<'a, REG, Lqie>;
impl<'a, REG> LqieW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lqie::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lqie::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1be {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1be> for bool {
    #[inline(always)]
    fn from(variant: C1be) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BE` reader - Internal. Only to be used through TI provided API."]
pub type C1beR = crate::BitReader<C1be>;
impl C1beR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1be {
        match self.bits {
            true => C1be::En,
            false => C1be::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1be::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1be::Dis
    }
}
#[doc = "Field `C1BE` writer - Internal. Only to be used through TI provided API."]
pub type C1beW<'a, REG> = crate::BitWriter<'a, REG, C1be>;
impl<'a, REG> C1beW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1be::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1be::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ca2p {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ca2p> for bool {
    #[inline(always)]
    fn from(variant: Ca2p) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CA2P` reader - Internal. Only to be used through TI provided API."]
pub type Ca2pR = crate::BitReader<Ca2p>;
impl Ca2pR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ca2p {
        match self.bits {
            true => Ca2p::En,
            false => Ca2p::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ca2p::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ca2p::Dis
    }
}
#[doc = "Field `CA2P` writer - Internal. Only to be used through TI provided API."]
pub type Ca2pW<'a, REG> = crate::BitWriter<'a, REG, Ca2p>;
impl<'a, REG> Ca2pW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ca2p::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ca2p::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdif {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pdif> for bool {
    #[inline(always)]
    fn from(variant: Pdif) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PDIF` reader - Internal. Only to be used through TI provided API."]
pub type PdifR = crate::BitReader<Pdif>;
impl PdifR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pdif {
        match self.bits {
            true => Pdif::En,
            false => Pdif::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pdif::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pdif::Dis
    }
}
#[doc = "Field `PDIF` writer - Internal. Only to be used through TI provided API."]
pub type PdifW<'a, REG> = crate::BitWriter<'a, REG, Pdif>;
impl<'a, REG> PdifW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pdif::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pdif::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fife {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Fife> for bool {
    #[inline(always)]
    fn from(variant: Fife) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFE` reader - Internal. Only to be used through TI provided API."]
pub type FifeR = crate::BitReader<Fife>;
impl FifeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fife {
        match self.bits {
            true => Fife::En,
            false => Fife::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fife::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fife::Dis
    }
}
#[doc = "Field `FIFE` writer - Internal. Only to be used through TI provided API."]
pub type FifeW<'a, REG> = crate::BitWriter<'a, REG, Fife>;
impl<'a, REG> FifeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fife::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fife::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mafi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mafi> for bool {
    #[inline(always)]
    fn from(variant: Mafi) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MAFI` reader - Internal. Only to be used through TI provided API."]
pub type MafiR = crate::BitReader<Mafi>;
impl MafiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mafi {
        match self.bits {
            true => Mafi::En,
            false => Mafi::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mafi::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mafi::Dis
    }
}
#[doc = "Field `MAFI` writer - Internal. Only to be used through TI provided API."]
pub type MafiW<'a, REG> = crate::BitWriter<'a, REG, Mafi>;
impl<'a, REG> MafiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mafi::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mafi::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mafc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mafc> for bool {
    #[inline(always)]
    fn from(variant: Mafc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MAFC` reader - Internal. Only to be used through TI provided API."]
pub type MafcR = crate::BitReader<Mafc>;
impl MafcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mafc {
        match self.bits {
            true => Mafc::En,
            false => Mafc::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mafc::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mafc::Dis
    }
}
#[doc = "Field `MAFC` writer - Internal. Only to be used through TI provided API."]
pub type MafcW<'a, REG> = crate::BitWriter<'a, REG, Mafc>;
impl<'a, REG> MafcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mafc::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mafc::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swqu {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Swqu> for bool {
    #[inline(always)]
    fn from(variant: Swqu) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SWQU` reader - Internal. Only to be used through TI provided API."]
pub type SwquR = crate::BitReader<Swqu>;
impl SwquR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Swqu {
        match self.bits {
            true => Swqu::En,
            false => Swqu::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Swqu::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Swqu::Dis
    }
}
#[doc = "Field `SWQU` writer - Internal. Only to be used through TI provided API."]
pub type SwquW<'a, REG> = crate::BitWriter<'a, REG, Swqu>;
impl<'a, REG> SwquW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Swqu::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Swqu::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sofd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Sofd> for bool {
    #[inline(always)]
    fn from(variant: Sofd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SOFD` reader - Internal. Only to be used through TI provided API."]
pub type SofdR = crate::BitReader<Sofd>;
impl SofdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sofd {
        match self.bits {
            true => Sofd::En,
            false => Sofd::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Sofd::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Sofd::Dis
    }
}
#[doc = "Field `SOFD` writer - Internal. Only to be used through TI provided API."]
pub type SofdW<'a, REG> = crate::BitWriter<'a, REG, Sofd>;
impl<'a, REG> SofdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Sofd::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Sofd::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mlse {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mlse> for bool {
    #[inline(always)]
    fn from(variant: Mlse) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MLSE` reader - Internal. Only to be used through TI provided API."]
pub type MlseR = crate::BitReader<Mlse>;
impl MlseR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mlse {
        match self.bits {
            true => Mlse::En,
            false => Mlse::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mlse::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mlse::Dis
    }
}
#[doc = "Field `MLSE` writer - Internal. Only to be used through TI provided API."]
pub type MlseW<'a, REG> = crate::BitWriter<'a, REG, Mlse>;
impl<'a, REG> MlseW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mlse::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mlse::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vite {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Vite> for bool {
    #[inline(always)]
    fn from(variant: Vite) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `VITE` reader - Internal. Only to be used through TI provided API."]
pub type ViteR = crate::BitReader<Vite>;
impl ViteR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Vite {
        match self.bits {
            true => Vite::En,
            false => Vite::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Vite::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Vite::Dis
    }
}
#[doc = "Field `VITE` writer - Internal. Only to be used through TI provided API."]
pub type ViteW<'a, REG> = crate::BitWriter<'a, REG, Vite>;
impl<'a, REG> ViteW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Vite::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Vite::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmix(&self) -> CmixR {
        CmixR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn codc(&self) -> CodcR {
        CodcR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mge0(&self) -> Mge0R {
        Mge0R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mge1(&self) -> Mge1R {
        Mge1R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iqmc(&self) -> IqmcR {
        IqmcR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bdec(&self) -> BdecR {
        BdecR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn chfi(&self) -> ChfiR {
        ChfiR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fidc(&self) -> FidcR {
        FidcR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn frac(&self) -> FracR {
        FracR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fb2pll(&self) -> Fb2pllR {
        Fb2pllR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hilbdisc(&self) -> HilbdiscR {
        HilbdiscR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif2(&self) -> Pdif2R {
        Pdif2R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sinf(&self) -> SinfR {
        SinfR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cohr(&self) -> CohrR {
        CohrR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phasecorr(&self) -> PhasecorrR {
        PhasecorrR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dsbu(&self) -> DsbuR {
        DsbuR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(&self) -> StimR {
        StimR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn f4ba(&self) -> F4baR {
        F4baR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lqie(&self) -> LqieR {
        LqieR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1be(&self) -> C1beR {
        C1beR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ca2p(&self) -> Ca2pR {
        Ca2pR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif(&self) -> PdifR {
        PdifR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fife(&self) -> FifeR {
        FifeR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafi(&self) -> MafiR {
        MafiR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(&self) -> MafcR {
        MafcR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swqu(&self) -> SwquR {
        SwquR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sofd(&self) -> SofdR {
        SofdR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mlse(&self) -> MlseR {
        MlseR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vite(&self) -> ViteR {
        ViteR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cmix(&mut self) -> CmixW<Demenable1Demenable0Spec> {
        CmixW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn codc(&mut self) -> CodcW<Demenable1Demenable0Spec> {
        CodcW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mge0(&mut self) -> Mge0W<Demenable1Demenable0Spec> {
        Mge0W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mge1(&mut self) -> Mge1W<Demenable1Demenable0Spec> {
        Mge1W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iqmc(&mut self) -> IqmcW<Demenable1Demenable0Spec> {
        IqmcW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bdec(&mut self) -> BdecW<Demenable1Demenable0Spec> {
        BdecW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn chfi(&mut self) -> ChfiW<Demenable1Demenable0Spec> {
        ChfiW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fidc(&mut self) -> FidcW<Demenable1Demenable0Spec> {
        FidcW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn frac(&mut self) -> FracW<Demenable1Demenable0Spec> {
        FracW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fb2pll(&mut self) -> Fb2pllW<Demenable1Demenable0Spec> {
        Fb2pllW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hilbdisc(&mut self) -> HilbdiscW<Demenable1Demenable0Spec> {
        HilbdiscW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdif2(&mut self) -> Pdif2W<Demenable1Demenable0Spec> {
        Pdif2W::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sinf(&mut self) -> SinfW<Demenable1Demenable0Spec> {
        SinfW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohr(&mut self) -> CohrW<Demenable1Demenable0Spec> {
        CohrW::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phasecorr(&mut self) -> PhasecorrW<Demenable1Demenable0Spec> {
        PhasecorrW::new(self, 14)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsbu(&mut self) -> DsbuW<Demenable1Demenable0Spec> {
        DsbuW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stim(&mut self) -> StimW<Demenable1Demenable0Spec> {
        StimW::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn f4ba(&mut self) -> F4baW<Demenable1Demenable0Spec> {
        F4baW::new(self, 18)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lqie(&mut self) -> LqieW<Demenable1Demenable0Spec> {
        LqieW::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1be(&mut self) -> C1beW<Demenable1Demenable0Spec> {
        C1beW::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ca2p(&mut self) -> Ca2pW<Demenable1Demenable0Spec> {
        Ca2pW::new(self, 21)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdif(&mut self) -> PdifW<Demenable1Demenable0Spec> {
        PdifW::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fife(&mut self) -> FifeW<Demenable1Demenable0Spec> {
        FifeW::new(self, 23)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mafi(&mut self) -> MafiW<Demenable1Demenable0Spec> {
        MafiW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mafc(&mut self) -> MafcW<Demenable1Demenable0Spec> {
        MafcW::new(self, 25)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swqu(&mut self) -> SwquW<Demenable1Demenable0Spec> {
        SwquW::new(self, 26)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sofd(&mut self) -> SofdW<Demenable1Demenable0Spec> {
        SofdW::new(self, 27)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mlse(&mut self) -> MlseW<Demenable1Demenable0Spec> {
        MlseW::new(self, 28)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vite(&mut self) -> ViteW<Demenable1Demenable0Spec> {
        ViteW::new(self, 29)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demenable1_demenable0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demenable1_demenable0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demenable1Demenable0Spec;
impl crate::RegisterSpec for Demenable1Demenable0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demenable1_demenable0::R`](R) reader structure"]
impl crate::Readable for Demenable1Demenable0Spec {}
#[doc = "`write(|w| ..)` method takes [`demenable1_demenable0::W`](W) writer structure"]
impl crate::Writable for Demenable1Demenable0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMENABLE1_DEMENABLE0 to value 0"]
impl crate::Resettable for Demenable1Demenable0Spec {
    const RESET_VALUE: u32 = 0;
}
