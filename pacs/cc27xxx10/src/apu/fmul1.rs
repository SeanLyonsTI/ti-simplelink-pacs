#[doc = "Register `FMUL1` reader"]
pub type R = crate::R<Fmul1Spec>;
#[doc = "Register `FMUL1` writer"]
pub type W = crate::W<Fmul1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Kmult = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mult = 0,
}
impl From<Op> for bool {
    #[inline(always)]
    fn from(variant: Op) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OP` reader - Internal. Only to be used through TI provided API."]
pub type OpR = crate::BitReader<Op>;
impl OpR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Op {
        match self.bits {
            true => Op::Kmult,
            false => Op::Mult,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_kmult(&self) -> bool {
        *self == Op::Kmult
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mult(&self) -> bool {
        *self == Op::Mult
    }
}
#[doc = "Field `OP` writer - Internal. Only to be used through TI provided API."]
pub type OpW<'a, REG> = crate::BitWriter<'a, REG, Op>;
impl<'a, REG> OpW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn kmult(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Kmult)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mult(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Mult)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Rndmul {
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Awayz = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Nearu = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ninf = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pinf = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Zero = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Neare = 0,
}
impl From<Rndmul> for u8 {
    #[inline(always)]
    fn from(variant: Rndmul) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rndmul {
    type Ux = u8;
}
impl crate::IsEnum for Rndmul {}
#[doc = "Field `RNDMUL` reader - Internal. Only to be used through TI provided API."]
pub type RndmulR = crate::FieldReader<Rndmul>;
impl RndmulR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rndmul> {
        match self.bits {
            5 => Some(Rndmul::Awayz),
            4 => Some(Rndmul::Nearu),
            3 => Some(Rndmul::Ninf),
            2 => Some(Rndmul::Pinf),
            1 => Some(Rndmul::Zero),
            0 => Some(Rndmul::Neare),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_awayz(&self) -> bool {
        *self == Rndmul::Awayz
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nearu(&self) -> bool {
        *self == Rndmul::Nearu
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ninf(&self) -> bool {
        *self == Rndmul::Ninf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pinf(&self) -> bool {
        *self == Rndmul::Pinf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rndmul::Zero
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_neare(&self) -> bool {
        *self == Rndmul::Neare
    }
}
#[doc = "Field `RNDMUL` writer - Internal. Only to be used through TI provided API."]
pub type RndmulW<'a, REG> = crate::FieldWriter<'a, REG, 3, Rndmul>;
impl<'a, REG> RndmulW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn awayz(self) -> &'a mut crate::W<REG> {
        self.variant(Rndmul::Awayz)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nearu(self) -> &'a mut crate::W<REG> {
        self.variant(Rndmul::Nearu)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ninf(self) -> &'a mut crate::W<REG> {
        self.variant(Rndmul::Ninf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pinf(self) -> &'a mut crate::W<REG> {
        self.variant(Rndmul::Pinf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Rndmul::Zero)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn neare(self) -> &'a mut crate::W<REG> {
        self.variant(Rndmul::Neare)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Rndaddsub {
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Awayz = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Nearu = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ninf = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pinf = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Zero = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Neare = 0,
}
impl From<Rndaddsub> for u8 {
    #[inline(always)]
    fn from(variant: Rndaddsub) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rndaddsub {
    type Ux = u8;
}
impl crate::IsEnum for Rndaddsub {}
#[doc = "Field `RNDADDSUB` reader - Internal. Only to be used through TI provided API."]
pub type RndaddsubR = crate::FieldReader<Rndaddsub>;
impl RndaddsubR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rndaddsub> {
        match self.bits {
            5 => Some(Rndaddsub::Awayz),
            4 => Some(Rndaddsub::Nearu),
            3 => Some(Rndaddsub::Ninf),
            2 => Some(Rndaddsub::Pinf),
            1 => Some(Rndaddsub::Zero),
            0 => Some(Rndaddsub::Neare),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_awayz(&self) -> bool {
        *self == Rndaddsub::Awayz
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nearu(&self) -> bool {
        *self == Rndaddsub::Nearu
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ninf(&self) -> bool {
        *self == Rndaddsub::Ninf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pinf(&self) -> bool {
        *self == Rndaddsub::Pinf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rndaddsub::Zero
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_neare(&self) -> bool {
        *self == Rndaddsub::Neare
    }
}
#[doc = "Field `RNDADDSUB` writer - Internal. Only to be used through TI provided API."]
pub type RndaddsubW<'a, REG> = crate::FieldWriter<'a, REG, 3, Rndaddsub>;
impl<'a, REG> RndaddsubW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn awayz(self) -> &'a mut crate::W<REG> {
        self.variant(Rndaddsub::Awayz)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nearu(self) -> &'a mut crate::W<REG> {
        self.variant(Rndaddsub::Nearu)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ninf(self) -> &'a mut crate::W<REG> {
        self.variant(Rndaddsub::Ninf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pinf(self) -> &'a mut crate::W<REG> {
        self.variant(Rndaddsub::Pinf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Rndaddsub::Zero)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn neare(self) -> &'a mut crate::W<REG> {
        self.variant(Rndaddsub::Neare)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn op(&self) -> OpR {
        OpR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rndmul(&self) -> RndmulR {
        RndmulR::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bits 4:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rndaddsub(&self) -> RndaddsubR {
        RndaddsubR::new(((self.bits >> 4) & 7) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn op(&mut self) -> OpW<Fmul1Spec> {
        OpW::new(self, 0)
    }
    #[doc = "Bits 1:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rndmul(&mut self) -> RndmulW<Fmul1Spec> {
        RndmulW::new(self, 1)
    }
    #[doc = "Bits 4:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rndaddsub(&mut self) -> RndaddsubW<Fmul1Spec> {
        RndaddsubW::new(self, 4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fmul1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fmul1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fmul1Spec;
impl crate::RegisterSpec for Fmul1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fmul1::R`](R) reader structure"]
impl crate::Readable for Fmul1Spec {}
#[doc = "`write(|w| ..)` method takes [`fmul1::W`](W) writer structure"]
impl crate::Writable for Fmul1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FMUL1 to value 0"]
impl crate::Resettable for Fmul1Spec {
    const RESET_VALUE: u32 = 0;
}
