#[doc = "Register `DEMENABLE1` reader"]
pub type R = crate::R<Demenable1Spec>;
#[doc = "Register `DEMENABLE1` writer"]
pub type W = crate::W<Demenable1Spec>;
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
    pub fn dsbu(&self) -> DsbuR {
        DsbuR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(&self) -> StimR {
        StimR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn f4ba(&self) -> F4baR {
        F4baR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lqie(&self) -> LqieR {
        LqieR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1be(&self) -> C1beR {
        C1beR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ca2p(&self) -> Ca2pR {
        Ca2pR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif(&self) -> PdifR {
        PdifR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fife(&self) -> FifeR {
        FifeR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafi(&self) -> MafiR {
        MafiR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(&self) -> MafcR {
        MafcR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swqu(&self) -> SwquR {
        SwquR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sofd(&self) -> SofdR {
        SofdR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mlse(&self) -> MlseR {
        MlseR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vite(&self) -> ViteR {
        ViteR::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsbu(&mut self) -> DsbuW<Demenable1Spec> {
        DsbuW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stim(&mut self) -> StimW<Demenable1Spec> {
        StimW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn f4ba(&mut self) -> F4baW<Demenable1Spec> {
        F4baW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lqie(&mut self) -> LqieW<Demenable1Spec> {
        LqieW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1be(&mut self) -> C1beW<Demenable1Spec> {
        C1beW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ca2p(&mut self) -> Ca2pW<Demenable1Spec> {
        Ca2pW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdif(&mut self) -> PdifW<Demenable1Spec> {
        PdifW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fife(&mut self) -> FifeW<Demenable1Spec> {
        FifeW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mafi(&mut self) -> MafiW<Demenable1Spec> {
        MafiW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mafc(&mut self) -> MafcW<Demenable1Spec> {
        MafcW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swqu(&mut self) -> SwquW<Demenable1Spec> {
        SwquW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sofd(&mut self) -> SofdW<Demenable1Spec> {
        SofdW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mlse(&mut self) -> MlseW<Demenable1Spec> {
        MlseW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vite(&mut self) -> ViteW<Demenable1Spec> {
        ViteW::new(self, 13)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demenable1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demenable1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demenable1Spec;
impl crate::RegisterSpec for Demenable1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demenable1::R`](R) reader structure"]
impl crate::Readable for Demenable1Spec {}
#[doc = "`write(|w| ..)` method takes [`demenable1::W`](W) writer structure"]
impl crate::Writable for Demenable1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMENABLE1 to value 0"]
impl crate::Resettable for Demenable1Spec {
    const RESET_VALUE: u32 = 0;
}
