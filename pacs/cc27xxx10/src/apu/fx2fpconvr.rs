#[doc = "Register `FX2FPCONVR` writer"]
pub type W = crate::W<Fx2fpconvrSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Init {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Init> for bool {
    #[inline(always)]
    fn from(variant: Init) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INIT` writer - Internal. Only to be used through TI provided API."]
pub type InitW<'a, REG> = crate::BitWriter<'a, REG, Init>;
impl<'a, REG> InitW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Init::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Init::Zero)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn init(&mut self) -> InitW<'_, Fx2fpconvrSpec> {
        InitW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fx2fpconvr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fx2fpconvrSpec;
impl crate::RegisterSpec for Fx2fpconvrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`fx2fpconvr::W`](W) writer structure"]
impl crate::Writable for Fx2fpconvrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FX2FPCONVR to value 0"]
impl crate::Resettable for Fx2fpconvrSpec {}
