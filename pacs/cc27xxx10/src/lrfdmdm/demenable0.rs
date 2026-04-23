#[doc = "Register `DEMENABLE0` reader"]
pub type R = crate::R<Demenable0Spec>;
#[doc = "Register `DEMENABLE0` writer"]
pub type W = crate::W<Demenable0Spec>;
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
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cmix(&mut self) -> CmixW<Demenable0Spec> {
        CmixW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn codc(&mut self) -> CodcW<Demenable0Spec> {
        CodcW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mge0(&mut self) -> Mge0W<Demenable0Spec> {
        Mge0W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mge1(&mut self) -> Mge1W<Demenable0Spec> {
        Mge1W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iqmc(&mut self) -> IqmcW<Demenable0Spec> {
        IqmcW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bdec(&mut self) -> BdecW<Demenable0Spec> {
        BdecW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn chfi(&mut self) -> ChfiW<Demenable0Spec> {
        ChfiW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fidc(&mut self) -> FidcW<Demenable0Spec> {
        FidcW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn frac(&mut self) -> FracW<Demenable0Spec> {
        FracW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fb2pll(&mut self) -> Fb2pllW<Demenable0Spec> {
        Fb2pllW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hilbdisc(&mut self) -> HilbdiscW<Demenable0Spec> {
        HilbdiscW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdif2(&mut self) -> Pdif2W<Demenable0Spec> {
        Pdif2W::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sinf(&mut self) -> SinfW<Demenable0Spec> {
        SinfW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohr(&mut self) -> CohrW<Demenable0Spec> {
        CohrW::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phasecorr(&mut self) -> PhasecorrW<Demenable0Spec> {
        PhasecorrW::new(self, 14)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demenable0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demenable0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demenable0Spec;
impl crate::RegisterSpec for Demenable0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demenable0::R`](R) reader structure"]
impl crate::Readable for Demenable0Spec {}
#[doc = "`write(|w| ..)` method takes [`demenable0::W`](W) writer structure"]
impl crate::Writable for Demenable0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMENABLE0 to value 0"]
impl crate::Resettable for Demenable0Spec {
    const RESET_VALUE: u32 = 0;
}
