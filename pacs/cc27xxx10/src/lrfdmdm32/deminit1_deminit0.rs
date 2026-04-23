#[doc = "Register `DEMINIT1_DEMINIT0` writer"]
pub type W = crate::W<Deminit1Deminit0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmix {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Cmix> for bool {
    #[inline(always)]
    fn from(variant: Cmix) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Cmix::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Cmix::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Codc> for bool {
    #[inline(always)]
    fn from(variant: Codc) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Codc::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Codc::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mge0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Mge0> for bool {
    #[inline(always)]
    fn from(variant: Mge0) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Mge0::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Mge0::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mge1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Mge1> for bool {
    #[inline(always)]
    fn from(variant: Mge1) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Mge1::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Mge1::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iqmc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Iqmc> for bool {
    #[inline(always)]
    fn from(variant: Iqmc) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Iqmc::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Iqmc::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bdec {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Bdec> for bool {
    #[inline(always)]
    fn from(variant: Bdec) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Bdec::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Bdec::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chfi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Chfi> for bool {
    #[inline(always)]
    fn from(variant: Chfi) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Chfi::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Chfi::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fidc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Fidc> for bool {
    #[inline(always)]
    fn from(variant: Fidc) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Fidc::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Fidc::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frac {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Frac> for bool {
    #[inline(always)]
    fn from(variant: Frac) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Frac::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Frac::NoEffect)
    }
}
#[doc = "Field `FB2PLL` writer - Internal. Only to be used through TI provided API."]
pub type Fb2pllW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HILBDISC` writer - Internal. Only to be used through TI provided API."]
pub type HilbdiscW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIF2` writer - Internal. Only to be used through TI provided API."]
pub type Pdif2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SINF` writer - Internal. Only to be used through TI provided API."]
pub type SinfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COHR` writer - Internal. Only to be used through TI provided API."]
pub type CohrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PHASECORR` writer - Internal. Only to be used through TI provided API."]
pub type PhasecorrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dsbu {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Dsbu> for bool {
    #[inline(always)]
    fn from(variant: Dsbu) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbu::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbu::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stim {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Stim> for bool {
    #[inline(always)]
    fn from(variant: Stim) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Stim::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Stim::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum F4ba {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<F4ba> for bool {
    #[inline(always)]
    fn from(variant: F4ba) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(F4ba::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(F4ba::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lqie {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Lqie> for bool {
    #[inline(always)]
    fn from(variant: Lqie) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Lqie::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Lqie::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1be {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<C1be> for bool {
    #[inline(always)]
    fn from(variant: C1be) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(C1be::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(C1be::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ca2p {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Ca2p> for bool {
    #[inline(always)]
    fn from(variant: Ca2p) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Ca2p::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Ca2p::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdif {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Pdif> for bool {
    #[inline(always)]
    fn from(variant: Pdif) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Pdif::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Pdif::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fife {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Fife> for bool {
    #[inline(always)]
    fn from(variant: Fife) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Fife::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Fife::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mafi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Mafi> for bool {
    #[inline(always)]
    fn from(variant: Mafi) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Mafi::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Mafi::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mafc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Mafc> for bool {
    #[inline(always)]
    fn from(variant: Mafc) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Mafc::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Mafc::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swqu {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Swqu> for bool {
    #[inline(always)]
    fn from(variant: Swqu) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Swqu::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Swqu::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sofd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Sofd> for bool {
    #[inline(always)]
    fn from(variant: Sofd) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Sofd::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Sofd::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mlse {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Mlse> for bool {
    #[inline(always)]
    fn from(variant: Mlse) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Mlse::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Mlse::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vite {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Vite> for bool {
    #[inline(always)]
    fn from(variant: Vite) -> Self {
        variant as u8 != 0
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
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Vite::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Vite::NoEffect)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cmix(&mut self) -> CmixW<Deminit1Deminit0Spec> {
        CmixW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn codc(&mut self) -> CodcW<Deminit1Deminit0Spec> {
        CodcW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mge0(&mut self) -> Mge0W<Deminit1Deminit0Spec> {
        Mge0W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mge1(&mut self) -> Mge1W<Deminit1Deminit0Spec> {
        Mge1W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iqmc(&mut self) -> IqmcW<Deminit1Deminit0Spec> {
        IqmcW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bdec(&mut self) -> BdecW<Deminit1Deminit0Spec> {
        BdecW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn chfi(&mut self) -> ChfiW<Deminit1Deminit0Spec> {
        ChfiW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fidc(&mut self) -> FidcW<Deminit1Deminit0Spec> {
        FidcW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn frac(&mut self) -> FracW<Deminit1Deminit0Spec> {
        FracW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fb2pll(&mut self) -> Fb2pllW<Deminit1Deminit0Spec> {
        Fb2pllW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hilbdisc(&mut self) -> HilbdiscW<Deminit1Deminit0Spec> {
        HilbdiscW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdif2(&mut self) -> Pdif2W<Deminit1Deminit0Spec> {
        Pdif2W::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sinf(&mut self) -> SinfW<Deminit1Deminit0Spec> {
        SinfW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohr(&mut self) -> CohrW<Deminit1Deminit0Spec> {
        CohrW::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phasecorr(&mut self) -> PhasecorrW<Deminit1Deminit0Spec> {
        PhasecorrW::new(self, 14)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsbu(&mut self) -> DsbuW<Deminit1Deminit0Spec> {
        DsbuW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stim(&mut self) -> StimW<Deminit1Deminit0Spec> {
        StimW::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn f4ba(&mut self) -> F4baW<Deminit1Deminit0Spec> {
        F4baW::new(self, 18)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lqie(&mut self) -> LqieW<Deminit1Deminit0Spec> {
        LqieW::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1be(&mut self) -> C1beW<Deminit1Deminit0Spec> {
        C1beW::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ca2p(&mut self) -> Ca2pW<Deminit1Deminit0Spec> {
        Ca2pW::new(self, 21)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdif(&mut self) -> PdifW<Deminit1Deminit0Spec> {
        PdifW::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fife(&mut self) -> FifeW<Deminit1Deminit0Spec> {
        FifeW::new(self, 23)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mafi(&mut self) -> MafiW<Deminit1Deminit0Spec> {
        MafiW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mafc(&mut self) -> MafcW<Deminit1Deminit0Spec> {
        MafcW::new(self, 25)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swqu(&mut self) -> SwquW<Deminit1Deminit0Spec> {
        SwquW::new(self, 26)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sofd(&mut self) -> SofdW<Deminit1Deminit0Spec> {
        SofdW::new(self, 27)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mlse(&mut self) -> MlseW<Deminit1Deminit0Spec> {
        MlseW::new(self, 28)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vite(&mut self) -> ViteW<Deminit1Deminit0Spec> {
        ViteW::new(self, 29)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`deminit1_deminit0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Deminit1Deminit0Spec;
impl crate::RegisterSpec for Deminit1Deminit0Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`deminit1_deminit0::W`](W) writer structure"]
impl crate::Writable for Deminit1Deminit0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMINIT1_DEMINIT0 to value 0"]
impl crate::Resettable for Deminit1Deminit0Spec {
    const RESET_VALUE: u32 = 0;
}
