#[doc = "Register `STROBES` writer"]
pub type W = crate::W<StrobesSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<S0> for bool {
    #[inline(always)]
    fn from(variant: S0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S0` writer - Internal. Only to be used through TI provided API."]
pub type S0W<'a, REG> = crate::BitWriter<'a, REG, S0>;
impl<'a, REG> S0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(S0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(S0::Zero)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s0(&mut self) -> S0W<StrobesSpec> {
        S0W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`strobes::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StrobesSpec;
impl crate::RegisterSpec for StrobesSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`strobes::W`](W) writer structure"]
impl crate::Writable for StrobesSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets STROBES to value 0"]
impl crate::Resettable for StrobesSpec {
    const RESET_VALUE: u32 = 0;
}
