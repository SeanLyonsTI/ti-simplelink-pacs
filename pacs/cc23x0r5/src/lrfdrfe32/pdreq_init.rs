#[doc = "Register `PDREQ_INIT` reader"]
pub type R = crate::R<PdreqInitSpec>;
#[doc = "Register `PDREQ_INIT` writer"]
pub type W = crate::W<PdreqInitSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topsm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Topsm> for bool {
    #[inline(always)]
    fn from(variant: Topsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOPSM` writer - Internal. Only to be used through TI provided API."]
pub type TopsmW<'a, REG> = crate::BitWriter<'a, REG, Topsm>;
impl<'a, REG> TopsmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loctim {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Loctim> for bool {
    #[inline(always)]
    fn from(variant: Loctim) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOCTIM` writer - Internal. Only to be used through TI provided API."]
pub type LoctimW<'a, REG> = crate::BitWriter<'a, REG, Loctim>;
impl<'a, REG> LoctimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Loctim::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Loctim::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acc0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Acc0> for bool {
    #[inline(always)]
    fn from(variant: Acc0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACC0` writer - Internal. Only to be used through TI provided API."]
pub type Acc0W<'a, REG> = crate::BitWriter<'a, REG, Acc0>;
impl<'a, REG> Acc0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Acc0::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Acc0::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acc1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Acc1> for bool {
    #[inline(always)]
    fn from(variant: Acc1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACC1` writer - Internal. Only to be used through TI provided API."]
pub type Acc1W<'a, REG> = crate::BitWriter<'a, REG, Acc1>;
impl<'a, REG> Acc1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Acc1::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Acc1::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topsmpdreq {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Topsmpdreq> for bool {
    #[inline(always)]
    fn from(variant: Topsmpdreq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOPSMPDREQ` reader - Internal. Only to be used through TI provided API."]
pub type TopsmpdreqR = crate::BitReader<Topsmpdreq>;
impl TopsmpdreqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Topsmpdreq {
        match self.bits {
            true => Topsmpdreq::One,
            false => Topsmpdreq::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Topsmpdreq::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Topsmpdreq::Zero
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
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Topsmpdreq::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Topsmpdreq::Zero)
    }
}
impl R {
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn topsmpdreq(&self) -> TopsmpdreqR {
        TopsmpdreqR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn topsm(&mut self) -> TopsmW<PdreqInitSpec> {
        TopsmW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn loctim(&mut self) -> LoctimW<PdreqInitSpec> {
        LoctimW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn acc0(&mut self) -> Acc0W<PdreqInitSpec> {
        Acc0W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn acc1(&mut self) -> Acc1W<PdreqInitSpec> {
        Acc1W::new(self, 3)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn topsmpdreq(&mut self) -> TopsmpdreqW<PdreqInitSpec> {
        TopsmpdreqW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pdreq_init::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pdreq_init::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PdreqInitSpec;
impl crate::RegisterSpec for PdreqInitSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pdreq_init::R`](R) reader structure"]
impl crate::Readable for PdreqInitSpec {}
#[doc = "`write(|w| ..)` method takes [`pdreq_init::W`](W) writer structure"]
impl crate::Writable for PdreqInitSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PDREQ_INIT to value 0"]
impl crate::Resettable for PdreqInitSpec {
    const RESET_VALUE: u32 = 0;
}
