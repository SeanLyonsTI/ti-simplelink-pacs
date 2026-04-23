#[doc = "Register `EVTCLR2` writer"]
pub type W = crate::W<Evtclr2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1beapos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1beapos> for bool {
    #[inline(always)]
    fn from(variant: C1beapos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEAPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1beaposW<'a, REG> = crate::BitWriter<'a, REG, C1beapos>;
impl<'a, REG> C1beaposW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1beapos::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1beapos::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1beaneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1beaneg> for bool {
    #[inline(always)]
    fn from(variant: C1beaneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEANEG` writer - Internal. Only to be used through TI provided API."]
pub type C1beanegW<'a, REG> = crate::BitWriter<'a, REG, C1beaneg>;
impl<'a, REG> C1beanegW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1beaneg::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1beaneg::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1beaany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1beaany> for bool {
    #[inline(always)]
    fn from(variant: C1beaany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEAANY` writer - Internal. Only to be used through TI provided API."]
pub type C1beaanyW<'a, REG> = crate::BitWriter<'a, REG, C1beaany>;
impl<'a, REG> C1beaanyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1beaany::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1beaany::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebpos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1bebpos> for bool {
    #[inline(always)]
    fn from(variant: C1bebpos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1bebposW<'a, REG> = crate::BitWriter<'a, REG, C1bebpos>;
impl<'a, REG> C1bebposW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebpos::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebpos::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1bebneg> for bool {
    #[inline(always)]
    fn from(variant: C1bebneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1bebnegW<'a, REG> = crate::BitWriter<'a, REG, C1bebneg>;
impl<'a, REG> C1bebnegW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebneg::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebneg::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1bebany> for bool {
    #[inline(always)]
    fn from(variant: C1bebany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBANY` writer - Internal. Only to be used through TI provided API."]
pub type C1bebanyW<'a, REG> = crate::BitWriter<'a, REG, C1bebany>;
impl<'a, REG> C1bebanyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebany::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebany::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becpos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1becpos> for bool {
    #[inline(always)]
    fn from(variant: C1becpos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1becposW<'a, REG> = crate::BitWriter<'a, REG, C1becpos>;
impl<'a, REG> C1becposW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1becpos::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1becpos::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1becneg> for bool {
    #[inline(always)]
    fn from(variant: C1becneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1becnegW<'a, REG> = crate::BitWriter<'a, REG, C1becneg>;
impl<'a, REG> C1becnegW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1becneg::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1becneg::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1becany> for bool {
    #[inline(always)]
    fn from(variant: C1becany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECANY` writer - Internal. Only to be used through TI provided API."]
pub type C1becanyW<'a, REG> = crate::BitWriter<'a, REG, C1becany>;
impl<'a, REG> C1becanyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1becany::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1becany::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becmbpos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1becmbpos> for bool {
    #[inline(always)]
    fn from(variant: C1becmbpos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECMBPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbposW<'a, REG> = crate::BitWriter<'a, REG, C1becmbpos>;
impl<'a, REG> C1becmbposW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbpos::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbpos::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becmbneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1becmbneg> for bool {
    #[inline(always)]
    fn from(variant: C1becmbneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECMBNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbnegW<'a, REG> = crate::BitWriter<'a, REG, C1becmbneg>;
impl<'a, REG> C1becmbnegW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbneg::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbneg::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becmbany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1becmbany> for bool {
    #[inline(always)]
    fn from(variant: C1becmbany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECMBANY` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbanyW<'a, REG> = crate::BitWriter<'a, REG, C1becmbany>;
impl<'a, REG> C1becmbanyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbany::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbany::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebloaded {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<C1bebloaded> for bool {
    #[inline(always)]
    fn from(variant: C1bebloaded) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBLOADED` writer - Internal. Only to be used through TI provided API."]
pub type C1bebloadedW<'a, REG> = crate::BitWriter<'a, REG, C1bebloaded>;
impl<'a, REG> C1bebloadedW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebloaded::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebloaded::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Gpi0> for bool {
    #[inline(always)]
    fn from(variant: Gpi0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI0` writer - Internal. Only to be used through TI provided API."]
pub type Gpi0W<'a, REG> = crate::BitWriter<'a, REG, Gpi0>;
impl<'a, REG> Gpi0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi0::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi0::Retain)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clear = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Retain = 0,
}
impl From<Gpi1> for bool {
    #[inline(always)]
    fn from(variant: Gpi1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI1` writer - Internal. Only to be used through TI provided API."]
pub type Gpi1W<'a, REG> = crate::BitWriter<'a, REG, Gpi1>;
impl<'a, REG> Gpi1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi1::Clear)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn retain(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi1::Retain)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1beapos(&mut self) -> C1beaposW<Evtclr2Spec> {
        C1beaposW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1beaneg(&mut self) -> C1beanegW<Evtclr2Spec> {
        C1beanegW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1beaany(&mut self) -> C1beaanyW<Evtclr2Spec> {
        C1beaanyW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bebpos(&mut self) -> C1bebposW<Evtclr2Spec> {
        C1bebposW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bebneg(&mut self) -> C1bebnegW<Evtclr2Spec> {
        C1bebnegW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bebany(&mut self) -> C1bebanyW<Evtclr2Spec> {
        C1bebanyW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becpos(&mut self) -> C1becposW<Evtclr2Spec> {
        C1becposW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becneg(&mut self) -> C1becnegW<Evtclr2Spec> {
        C1becnegW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becany(&mut self) -> C1becanyW<Evtclr2Spec> {
        C1becanyW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becmbpos(&mut self) -> C1becmbposW<Evtclr2Spec> {
        C1becmbposW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becmbneg(&mut self) -> C1becmbnegW<Evtclr2Spec> {
        C1becmbnegW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becmbany(&mut self) -> C1becmbanyW<Evtclr2Spec> {
        C1becmbanyW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bebloaded(&mut self) -> C1bebloadedW<Evtclr2Spec> {
        C1bebloadedW::new(self, 12)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi0(&mut self) -> Gpi0W<Evtclr2Spec> {
        Gpi0W::new(self, 14)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi1(&mut self) -> Gpi1W<Evtclr2Spec> {
        Gpi1W::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtclr2::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtclr2Spec;
impl crate::RegisterSpec for Evtclr2Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`evtclr2::W`](W) writer structure"]
impl crate::Writable for Evtclr2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTCLR2 to value 0"]
impl crate::Resettable for Evtclr2Spec {
    const RESET_VALUE: u32 = 0;
}
