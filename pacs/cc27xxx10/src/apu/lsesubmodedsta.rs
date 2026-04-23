#[doc = "Register `LSESUBMODEDSTA` reader"]
pub type R = crate::R<LsesubmodedstaSpec>;
#[doc = "Register `LSESUBMODEDSTA` writer"]
pub type W = crate::W<LsesubmodedstaSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Val {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Col = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Row = 0,
}
impl From<Val> for bool {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::BitReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Val {
        match self.bits {
            true => Val::Col,
            false => Val::Row,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_col(&self) -> bool {
        *self == Val::Col
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_row(&self) -> bool {
        *self == Val::Row
    }
}
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::BitWriter<'a, REG, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn col(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Col)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn row(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Row)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<LsesubmodedstaSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsesubmodedsta::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsesubmodedsta::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LsesubmodedstaSpec;
impl crate::RegisterSpec for LsesubmodedstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lsesubmodedsta::R`](R) reader structure"]
impl crate::Readable for LsesubmodedstaSpec {}
#[doc = "`write(|w| ..)` method takes [`lsesubmodedsta::W`](W) writer structure"]
impl crate::Writable for LsesubmodedstaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LSESUBMODEDSTA to value 0"]
impl crate::Resettable for LsesubmodedstaSpec {
    const RESET_VALUE: u32 = 0;
}
