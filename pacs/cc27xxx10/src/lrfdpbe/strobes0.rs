#[doc = "Register `STROBES0` writer"]
pub type W = crate::W<Strobes0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcapt0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcapt0> for bool {
    #[inline(always)]
    fn from(variant: Systcapt0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCAPT0` writer - Internal. Only to be used through TI provided API."]
pub type Systcapt0W<'a, REG> = crate::BitWriter<'a, REG, Systcapt0>;
impl<'a, REG> Systcapt0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcapt1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcapt1> for bool {
    #[inline(always)]
    fn from(variant: Systcapt1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCAPT1` writer - Internal. Only to be used through TI provided API."]
pub type Systcapt1W<'a, REG> = crate::BitWriter<'a, REG, Systcapt1>;
impl<'a, REG> Systcapt1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcapt2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcapt2> for bool {
    #[inline(always)]
    fn from(variant: Systcapt2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCAPT2` writer - Internal. Only to be used through TI provided API."]
pub type Systcapt2W<'a, REG> = crate::BitWriter<'a, REG, Systcapt2>;
impl<'a, REG> Systcapt2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt2::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Systcapt2::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmatrig {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Arm = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Dmatrig> for bool {
    #[inline(always)]
    fn from(variant: Dmatrig) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMATRIG` writer - Internal. Only to be used through TI provided API."]
pub type DmatrigW<'a, REG> = crate::BitWriter<'a, REG, Dmatrig>;
impl<'a, REG> DmatrigW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn arm(self) -> &'a mut crate::W<REG> {
        self.variant(Dmatrig::Arm)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Dmatrig::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rtrig {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Arm = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<S2rtrig> for bool {
    #[inline(always)]
    fn from(variant: S2rtrig) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S2RTRIG` writer - Internal. Only to be used through TI provided API."]
pub type S2rtrigW<'a, REG> = crate::BitWriter<'a, REG, S2rtrig>;
impl<'a, REG> S2rtrigW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn arm(self) -> &'a mut crate::W<REG> {
        self.variant(S2rtrig::Arm)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(S2rtrig::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timcapt0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Timcapt0> for bool {
    #[inline(always)]
    fn from(variant: Timcapt0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMCAPT0` writer - Internal. Only to be used through TI provided API."]
pub type Timcapt0W<'a, REG> = crate::BitWriter<'a, REG, Timcapt0>;
impl<'a, REG> Timcapt0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Timcapt0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Timcapt0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timcapt1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Timcapt1> for bool {
    #[inline(always)]
    fn from(variant: Timcapt1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMCAPT1` writer - Internal. Only to be used through TI provided API."]
pub type Timcapt1W<'a, REG> = crate::BitWriter<'a, REG, Timcapt1>;
impl<'a, REG> Timcapt1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Timcapt1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Timcapt1::Zero)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcapt0(&mut self) -> Systcapt0W<Strobes0Spec> {
        Systcapt0W::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcapt1(&mut self) -> Systcapt1W<Strobes0Spec> {
        Systcapt1W::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn systcapt2(&mut self) -> Systcapt2W<Strobes0Spec> {
        Systcapt2W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dmatrig(&mut self) -> DmatrigW<Strobes0Spec> {
        DmatrigW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s2rtrig(&mut self) -> S2rtrigW<Strobes0Spec> {
        S2rtrigW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timcapt0(&mut self) -> Timcapt0W<Strobes0Spec> {
        Timcapt0W::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timcapt1(&mut self) -> Timcapt1W<Strobes0Spec> {
        Timcapt1W::new(self, 6)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strobes0::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Strobes0Spec;
impl crate::RegisterSpec for Strobes0Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`strobes0::W`](W) writer structure"]
impl crate::Writable for Strobes0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets STROBES0 to value 0"]
impl crate::Resettable for Strobes0Spec {
    const RESET_VALUE: u32 = 0;
}
