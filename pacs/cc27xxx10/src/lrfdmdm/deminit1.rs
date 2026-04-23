#[doc = "Register `DEMINIT1` writer"]
pub type W = crate::W<Deminit1Spec>;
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
    pub fn dsbu(&mut self) -> DsbuW<Deminit1Spec> {
        DsbuW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stim(&mut self) -> StimW<Deminit1Spec> {
        StimW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn f4ba(&mut self) -> F4baW<Deminit1Spec> {
        F4baW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lqie(&mut self) -> LqieW<Deminit1Spec> {
        LqieW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1be(&mut self) -> C1beW<Deminit1Spec> {
        C1beW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ca2p(&mut self) -> Ca2pW<Deminit1Spec> {
        Ca2pW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdif(&mut self) -> PdifW<Deminit1Spec> {
        PdifW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fife(&mut self) -> FifeW<Deminit1Spec> {
        FifeW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mafi(&mut self) -> MafiW<Deminit1Spec> {
        MafiW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mafc(&mut self) -> MafcW<Deminit1Spec> {
        MafcW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swqu(&mut self) -> SwquW<Deminit1Spec> {
        SwquW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sofd(&mut self) -> SofdW<Deminit1Spec> {
        SofdW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mlse(&mut self) -> MlseW<Deminit1Spec> {
        MlseW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vite(&mut self) -> ViteW<Deminit1Spec> {
        ViteW::new(self, 13)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`deminit1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Deminit1Spec;
impl crate::RegisterSpec for Deminit1Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`deminit1::W`](W) writer structure"]
impl crate::Writable for Deminit1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMINIT1 to value 0"]
impl crate::Resettable for Deminit1Spec {
    const RESET_VALUE: u32 = 0;
}
