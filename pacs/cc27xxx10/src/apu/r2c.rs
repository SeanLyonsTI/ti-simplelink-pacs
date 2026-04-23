#[doc = "Register `R2C` reader"]
pub type R = crate::R<R2cSpec>;
#[doc = "Register `R2C` writer"]
pub type W = crate::W<R2cSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Op {
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Abs = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Ima = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Ra = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    R2cca = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    R2ca = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    R2cc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    R2c = 0,
}
impl From<Op> for u8 {
    #[inline(always)]
    fn from(variant: Op) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Op {
    type Ux = u8;
}
impl crate::IsEnum for Op {}
#[doc = "Field `OP` reader - Internal. Only to be used through TI provided API."]
pub type OpR = crate::FieldReader<Op>;
impl OpR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Op> {
        match self.bits {
            6 => Some(Op::Abs),
            5 => Some(Op::Ima),
            4 => Some(Op::Ra),
            3 => Some(Op::R2cca),
            2 => Some(Op::R2ca),
            1 => Some(Op::R2cc),
            0 => Some(Op::R2c),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_abs(&self) -> bool {
        *self == Op::Abs
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ima(&self) -> bool {
        *self == Op::Ima
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ra(&self) -> bool {
        *self == Op::Ra
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r2cca(&self) -> bool {
        *self == Op::R2cca
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r2ca(&self) -> bool {
        *self == Op::R2ca
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r2cc(&self) -> bool {
        *self == Op::R2cc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r2c(&self) -> bool {
        *self == Op::R2c
    }
}
#[doc = "Field `OP` writer - Internal. Only to be used through TI provided API."]
pub type OpW<'a, REG> = crate::FieldWriter<'a, REG, 3, Op>;
impl<'a, REG> OpW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn abs(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Abs)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ima(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Ima)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ra(self) -> &'a mut crate::W<REG> {
        self.variant(Op::Ra)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r2cca(self) -> &'a mut crate::W<REG> {
        self.variant(Op::R2cca)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r2ca(self) -> &'a mut crate::W<REG> {
        self.variant(Op::R2ca)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r2cc(self) -> &'a mut crate::W<REG> {
        self.variant(Op::R2cc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r2c(self) -> &'a mut crate::W<REG> {
        self.variant(Op::R2c)
    }
}
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn op(&self) -> OpR {
        OpR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn op(&mut self) -> OpW<R2cSpec> {
        OpW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`r2c::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`r2c::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct R2cSpec;
impl crate::RegisterSpec for R2cSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`r2c::R`](R) reader structure"]
impl crate::Readable for R2cSpec {}
#[doc = "`write(|w| ..)` method takes [`r2c::W`](W) writer structure"]
impl crate::Writable for R2cSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets R2C to value 0"]
impl crate::Resettable for R2cSpec {
    const RESET_VALUE: u32 = 0;
}
