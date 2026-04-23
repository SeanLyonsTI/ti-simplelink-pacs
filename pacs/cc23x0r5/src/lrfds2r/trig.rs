#[doc = "Register `TRIG` reader"]
pub type R = crate::R<TrigSpec>;
#[doc = "Register `TRIG` writer"]
pub type W = crate::W<TrigSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trig {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Arm = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Trig> for bool {
    #[inline(always)]
    fn from(variant: Trig) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TRIG` writer - Internal. Only to be used through TI provided API."]
pub type TrigW<'a, REG> = crate::BitWriter<'a, REG, Trig>;
impl<'a, REG> TrigW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn arm(self) -> &'a mut crate::W<REG> {
        self.variant(Trig::Arm)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Trig::NoEffect)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trig(&mut self) -> TrigW<TrigSpec> {
        TrigW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trig::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trig::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TrigSpec;
impl crate::RegisterSpec for TrigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trig::R`](R) reader structure"]
impl crate::Readable for TrigSpec {}
#[doc = "`write(|w| ..)` method takes [`trig::W`](W) writer structure"]
impl crate::Writable for TrigSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TRIG to value 0"]
impl crate::Resettable for TrigSpec {
    const RESET_VALUE: u32 = 0;
}
