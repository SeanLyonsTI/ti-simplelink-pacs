#[doc = "Register `TRCCTL` reader"]
pub type R = crate::R<TrcctlSpec>;
#[doc = "Register `TRCCTL` writer"]
pub type W = crate::W<TrcctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Send {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Send> for bool {
    #[inline(always)]
    fn from(variant: Send) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEND` writer - Internal. Only to be used through TI provided API."]
pub type SendW<'a, REG> = crate::BitWriter<'a, REG, Send>;
impl<'a, REG> SendW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Send::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Send::Zero)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn send(&mut self) -> SendW<'_, TrcctlSpec> {
        SendW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`trcctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`trcctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TrcctlSpec;
impl crate::RegisterSpec for TrcctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trcctl::R`](R) reader structure"]
impl crate::Readable for TrcctlSpec {}
#[doc = "`write(|w| ..)` method takes [`trcctl::W`](W) writer structure"]
impl crate::Writable for TrcctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TRCCTL to value 0"]
impl crate::Resettable for TrcctlSpec {}
