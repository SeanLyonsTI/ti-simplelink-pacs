#[doc = "Register `STRB2` writer"]
pub type W = crate::W<Strb2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bepeakd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bepeakd> for bool {
    #[inline(always)]
    fn from(variant: C1bepeakd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEPEAKD` writer - Internal. Only to be used through TI provided API."]
pub type C1bepeakdW<'a, REG> = crate::BitWriter<'a, REG, C1bepeakd>;
impl<'a, REG> C1bepeakdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakd::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakd::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bepeake {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bepeake> for bool {
    #[inline(always)]
    fn from(variant: C1bepeake) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEPEAKE` writer - Internal. Only to be used through TI provided API."]
pub type C1bepeakeW<'a, REG> = crate::BitWriter<'a, REG, C1bepeake>;
impl<'a, REG> C1bepeakeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeake::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeake::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bepeakf {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bepeakf> for bool {
    #[inline(always)]
    fn from(variant: C1bepeakf) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEPEAKF` writer - Internal. Only to be used through TI provided API."]
pub type C1bepeakfW<'a, REG> = crate::BitWriter<'a, REG, C1bepeakf>;
impl<'a, REG> C1bepeakfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakf::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakf::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bepeakde {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bepeakde> for bool {
    #[inline(always)]
    fn from(variant: C1bepeakde) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEPEAKDE` writer - Internal. Only to be used through TI provided API."]
pub type C1bepeakdeW<'a, REG> = crate::BitWriter<'a, REG, C1bepeakde>;
impl<'a, REG> C1bepeakdeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakde::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakde::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bepeakg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1bepeakg> for bool {
    #[inline(always)]
    fn from(variant: C1bepeakg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEPEAKG` writer - Internal. Only to be used through TI provided API."]
pub type C1bepeakgW<'a, REG> = crate::BitWriter<'a, REG, C1bepeakg>;
impl<'a, REG> C1bepeakgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakg::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1bepeakg::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becopy2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<C1becopy2> for bool {
    #[inline(always)]
    fn from(variant: C1becopy2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECOPY2` writer - Internal. Only to be used through TI provided API."]
pub type C1becopy2W<'a, REG> = crate::BitWriter<'a, REG, C1becopy2>;
impl<'a, REG> C1becopy2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(C1becopy2::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(C1becopy2::Zero)
    }
}
impl W {
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bepeakd(&mut self) -> C1bepeakdW<Strb2Spec> {
        C1bepeakdW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bepeake(&mut self) -> C1bepeakeW<Strb2Spec> {
        C1bepeakeW::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bepeakf(&mut self) -> C1bepeakfW<Strb2Spec> {
        C1bepeakfW::new(self, 18)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bepeakde(&mut self) -> C1bepeakdeW<Strb2Spec> {
        C1bepeakdeW::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bepeakg(&mut self) -> C1bepeakgW<Strb2Spec> {
        C1bepeakgW::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becopy2(&mut self) -> C1becopy2W<Strb2Spec> {
        C1becopy2W::new(self, 21)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strb2::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Strb2Spec;
impl crate::RegisterSpec for Strb2Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`strb2::W`](W) writer structure"]
impl crate::Writable for Strb2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets STRB2 to value 0"]
impl crate::Resettable for Strb2Spec {
    const RESET_VALUE: u32 = 0;
}
