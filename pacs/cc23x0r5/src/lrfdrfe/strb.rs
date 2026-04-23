#[doc = "Register `STRB` reader"]
pub type R = crate::R<StrbSpec>;
#[doc = "Register `STRB` writer"]
pub type W = crate::W<StrbSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmddone {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Yes = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    No = 0,
}
impl From<Cmddone> for bool {
    #[inline(always)]
    fn from(variant: Cmddone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CMDDONE` writer - Internal. Only to be used through TI provided API."]
pub type CmddoneW<'a, REG> = crate::BitWriter<'a, REG, Cmddone>;
impl<'a, REG> CmddoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn yes(self) -> &'a mut crate::W<REG> {
        self.variant(Cmddone::Yes)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no(self) -> &'a mut crate::W<REG> {
        self.variant(Cmddone::No)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evt0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Evt0> for bool {
    #[inline(always)]
    fn from(variant: Evt0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVT0` writer - Internal. Only to be used through TI provided API."]
pub type Evt0W<'a, REG> = crate::BitWriter<'a, REG, Evt0>;
impl<'a, REG> Evt0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Evt0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Evt0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evt1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Evt1> for bool {
    #[inline(always)]
    fn from(variant: Evt1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVT1` writer - Internal. Only to be used through TI provided API."]
pub type Evt1W<'a, REG> = crate::BitWriter<'a, REG, Evt1>;
impl<'a, REG> Evt1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Evt1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Evt1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcpt0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcpt0> for bool {
    #[inline(always)]
    fn from(variant: Systcpt0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCPT0` writer - Internal. Only to be used through TI provided API."]
pub type Systcpt0W<'a, REG> = crate::BitWriter<'a, REG, Systcpt0>;
impl<'a, REG> Systcpt0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Systcpt0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Systcpt0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcpt1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcpt1> for bool {
    #[inline(always)]
    fn from(variant: Systcpt1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCPT1` writer - Internal. Only to be used through TI provided API."]
pub type Systcpt1W<'a, REG> = crate::BitWriter<'a, REG, Systcpt1>;
impl<'a, REG> Systcpt1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Systcpt1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Systcpt1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcpt2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcpt2> for bool {
    #[inline(always)]
    fn from(variant: Systcpt2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCPT2` writer - Internal. Only to be used through TI provided API."]
pub type Systcpt2W<'a, REG> = crate::BitWriter<'a, REG, Systcpt2>;
impl<'a, REG> Systcpt2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Systcpt2::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Systcpt2::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmatrg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Dmatrg> for bool {
    #[inline(always)]
    fn from(variant: Dmatrg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMATRG` writer - Internal. Only to be used through TI provided API."]
pub type DmatrgW<'a, REG> = crate::BitWriter<'a, REG, Dmatrg>;
impl<'a, REG> DmatrgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dmatrg::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dmatrg::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rtrg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<S2rtrg> for bool {
    #[inline(always)]
    fn from(variant: S2rtrg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S2RTRG` reader - Internal. Only to be used through TI provided API."]
pub type S2rtrgR = crate::BitReader<S2rtrg>;
impl S2rtrgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> S2rtrg {
        match self.bits {
            true => S2rtrg::One,
            false => S2rtrg::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == S2rtrg::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == S2rtrg::Zero
    }
}
#[doc = "Field `S2RTRG` writer - Internal. Only to be used through TI provided API."]
pub type S2rtrgW<'a, REG> = crate::BitWriter<'a, REG, S2rtrg>;
impl<'a, REG> S2rtrgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(S2rtrg::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(S2rtrg::Zero)
    }
}
impl R {
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s2rtrg(&self) -> S2rtrgR {
        S2rtrgR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cmddone(&mut self) -> CmddoneW<StrbSpec> {
        CmddoneW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt0(&mut self) -> Evt0W<StrbSpec> {
        Evt0W::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn evt1(&mut self) -> Evt1W<StrbSpec> {
        Evt1W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcpt0(&mut self) -> Systcpt0W<StrbSpec> {
        Systcpt0W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcpt1(&mut self) -> Systcpt1W<StrbSpec> {
        Systcpt1W::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcpt2(&mut self) -> Systcpt2W<StrbSpec> {
        Systcpt2W::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dmatrg(&mut self) -> DmatrgW<StrbSpec> {
        DmatrgW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s2rtrg(&mut self) -> S2rtrgW<StrbSpec> {
        S2rtrgW::new(self, 7)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`strb::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strb::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StrbSpec;
impl crate::RegisterSpec for StrbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`strb::R`](R) reader structure"]
impl crate::Readable for StrbSpec {}
#[doc = "`write(|w| ..)` method takes [`strb::W`](W) writer structure"]
impl crate::Writable for StrbSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets STRB to value 0"]
impl crate::Resettable for StrbSpec {
    const RESET_VALUE: u32 = 0;
}
