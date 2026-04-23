#[doc = "Register `PDREQ_EVTCLR1` writer"]
pub type W = crate::W<PdreqEvtclr1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbegpi0> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi0) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi0::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi0::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbegpi1> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi1) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi1::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi1::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbegpi2> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi2) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi2::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi2::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbegpi3> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi3) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi3::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi3::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi4 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbegpi4> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi4) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi4::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi4::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbegpi5> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi5) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi5::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi5::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi6 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbegpi6> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi6) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi6::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi6::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbegpi7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Pbegpi7> for bool {
    #[inline(always)]
    fn from(variant: Pbegpi7) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi7::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Pbegpi7::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmprog {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Mdmprog> for bool {
    #[inline(always)]
    fn from(variant: Mdmprog) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmprog::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmprog::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxwrbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Rxwrbthr> for bool {
    #[inline(always)]
    fn from(variant: Rxwrbthr) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Rxwrbthr::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Rxwrbthr::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxrdbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Rxrdbthr> for bool {
    #[inline(always)]
    fn from(variant: Rxrdbthr) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Rxrdbthr::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Rxrdbthr::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txwrbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Txwrbthr> for bool {
    #[inline(always)]
    fn from(variant: Txwrbthr) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Txwrbthr::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Txwrbthr::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txrdbthr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Txrdbthr> for bool {
    #[inline(always)]
    fn from(variant: Txrdbthr) -> Self {
        variant as u8 != 0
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
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Txrdbthr::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Txrdbthr::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topsmpdreq {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Topsmpdreq> for bool {
    #[inline(always)]
    fn from(variant: Topsmpdreq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOPSMPDREQ` writer - Internal. Only to be used through TI provided API."]
pub type TopsmpdreqW<'a, REG> = crate::BitWriter<'a, REG, Topsmpdreq>;
impl<'a, REG> TopsmpdreqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Topsmpdreq::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Topsmpdreq::Off)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi0(&mut self) -> Pbegpi0W<PdreqEvtclr1Spec> {
        Pbegpi0W::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi1(&mut self) -> Pbegpi1W<PdreqEvtclr1Spec> {
        Pbegpi1W::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi2(&mut self) -> Pbegpi2W<PdreqEvtclr1Spec> {
        Pbegpi2W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi3(&mut self) -> Pbegpi3W<PdreqEvtclr1Spec> {
        Pbegpi3W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi4(&mut self) -> Pbegpi4W<PdreqEvtclr1Spec> {
        Pbegpi4W::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi5(&mut self) -> Pbegpi5W<PdreqEvtclr1Spec> {
        Pbegpi5W::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi6(&mut self) -> Pbegpi6W<PdreqEvtclr1Spec> {
        Pbegpi6W::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbegpi7(&mut self) -> Pbegpi7W<PdreqEvtclr1Spec> {
        Pbegpi7W::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmprog(&mut self) -> MdmprogW<PdreqEvtclr1Spec> {
        MdmprogW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxwrbthr(&mut self) -> RxwrbthrW<PdreqEvtclr1Spec> {
        RxwrbthrW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxrdbthr(&mut self) -> RxrdbthrW<PdreqEvtclr1Spec> {
        RxrdbthrW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txwrbthr(&mut self) -> TxwrbthrW<PdreqEvtclr1Spec> {
        TxwrbthrW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txrdbthr(&mut self) -> TxrdbthrW<PdreqEvtclr1Spec> {
        TxrdbthrW::new(self, 12)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn topsmpdreq(&mut self) -> TopsmpdreqW<PdreqEvtclr1Spec> {
        TopsmpdreqW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pdreq_evtclr1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PdreqEvtclr1Spec;
impl crate::RegisterSpec for PdreqEvtclr1Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`pdreq_evtclr1::W`](W) writer structure"]
impl crate::Writable for PdreqEvtclr1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PDREQ_EVTCLR1 to value 0"]
impl crate::Resettable for PdreqEvtclr1Spec {
    const RESET_VALUE: u32 = 0;
}
