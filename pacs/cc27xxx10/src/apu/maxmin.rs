#[doc = "Register `MAXMIN` reader"]
pub type R = crate::R<MaxminSpec>;
#[doc = "Register `MAXMIN` writer"]
pub type W = crate::W<MaxminSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Max = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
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
            true => Op::Max,
            false => Op::Min,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Op::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Op::Min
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
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Min)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn op(&self) -> OpR {
        OpR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn op(&mut self) -> OpW<MaxminSpec> {
        OpW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`maxmin::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`maxmin::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MaxminSpec;
impl crate::RegisterSpec for MaxminSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`maxmin::R`](R) reader structure"]
impl crate::Readable for MaxminSpec {}
#[doc = "`write(|w| ..)` method takes [`maxmin::W`](W) writer structure"]
impl crate::Writable for MaxminSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MAXMIN to value 0"]
impl crate::Resettable for MaxminSpec {
    const RESET_VALUE: u32 = 0;
}
