#[doc = "Register `FECAPT0_RDCAPT1` writer"]
pub type W = crate::W<Fecapt0Rdcapt1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mlsebit {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Mlsebit> for bool {
    #[inline(always)]
    fn from(variant: Mlsebit) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MLSEBIT` writer - Internal. Only to be used through TI provided API."]
pub type MlsebitW<'a, REG> = crate::BitWriter<'a, REG, Mlsebit>;
impl<'a, REG> MlsebitW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Mlsebit::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Mlsebit::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dsbu {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbu::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbu::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mafi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Mafi::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Mafi::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ca2p {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Ca2p::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Ca2p::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdif {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Pdif::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Pdif::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fife {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Fife::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Fife::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stim {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Stim::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Stim::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lqie {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Lqie::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Lqie::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sofd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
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
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Sofd::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Sofd::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bex0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bex0> for bool {
    #[inline(always)]
    fn from(variant: C1bex0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEX0` writer - Internal. Only to be used through TI provided API."]
pub type C1bex0W<'a, REG> = crate::BitWriter<'a, REG, C1bex0>;
impl<'a, REG> C1bex0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bex0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bex0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bex1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bex1> for bool {
    #[inline(always)]
    fn from(variant: C1bex1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEX1` writer - Internal. Only to be used through TI provided API."]
pub type C1bex1W<'a, REG> = crate::BitWriter<'a, REG, C1bex1>;
impl<'a, REG> C1bex1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bex1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bex1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bex2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bex2> for bool {
    #[inline(always)]
    fn from(variant: C1bex2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEX2` writer - Internal. Only to be used through TI provided API."]
pub type C1bex2W<'a, REG> = crate::BitWriter<'a, REG, C1bex2>;
impl<'a, REG> C1bex2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bex2::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bex2::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bex3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bex3> for bool {
    #[inline(always)]
    fn from(variant: C1bex3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEX3` writer - Internal. Only to be used through TI provided API."]
pub type C1bex3W<'a, REG> = crate::BitWriter<'a, REG, C1bex3>;
impl<'a, REG> C1bex3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bex3::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bex3::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cohrx {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Cohrx> for bool {
    #[inline(always)]
    fn from(variant: Cohrx) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `COHRX` writer - Internal. Only to be used through TI provided API."]
pub type CohrxW<'a, REG> = crate::BitWriter<'a, REG, Cohrx>;
impl<'a, REG> CohrxW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Cohrx::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Cohrx::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Val {
    #[doc = "8191: Internal. Only to be used through TI provided API."]
    Allones = 8191,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u16 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u16;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 13, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allzeros)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mlsebit(&mut self) -> MlsebitW<Fecapt0Rdcapt1Spec> {
        MlsebitW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsbu(&mut self) -> DsbuW<Fecapt0Rdcapt1Spec> {
        DsbuW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mafi(&mut self) -> MafiW<Fecapt0Rdcapt1Spec> {
        MafiW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ca2p(&mut self) -> Ca2pW<Fecapt0Rdcapt1Spec> {
        Ca2pW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdif(&mut self) -> PdifW<Fecapt0Rdcapt1Spec> {
        PdifW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fife(&mut self) -> FifeW<Fecapt0Rdcapt1Spec> {
        FifeW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn stim(&mut self) -> StimW<Fecapt0Rdcapt1Spec> {
        StimW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lqie(&mut self) -> LqieW<Fecapt0Rdcapt1Spec> {
        LqieW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sofd(&mut self) -> SofdW<Fecapt0Rdcapt1Spec> {
        SofdW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bex0(&mut self) -> C1bex0W<Fecapt0Rdcapt1Spec> {
        C1bex0W::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bex1(&mut self) -> C1bex1W<Fecapt0Rdcapt1Spec> {
        C1bex1W::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bex2(&mut self) -> C1bex2W<Fecapt0Rdcapt1Spec> {
        C1bex2W::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bex3(&mut self) -> C1bex3W<Fecapt0Rdcapt1Spec> {
        C1bex3W::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cohrx(&mut self) -> CohrxW<Fecapt0Rdcapt1Spec> {
        CohrxW::new(self, 13)
    }
    #[doc = "Bits 16:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<Fecapt0Rdcapt1Spec> {
        ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fecapt0_rdcapt1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fecapt0Rdcapt1Spec;
impl crate::RegisterSpec for Fecapt0Rdcapt1Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`fecapt0_rdcapt1::W`](W) writer structure"]
impl crate::Writable for Fecapt0Rdcapt1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FECAPT0_RDCAPT1 to value 0"]
impl crate::Resettable for Fecapt0Rdcapt1Spec {
    const RESET_VALUE: u32 = 0;
}
