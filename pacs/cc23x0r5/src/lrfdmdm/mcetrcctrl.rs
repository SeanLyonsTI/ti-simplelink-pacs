#[doc = "Register `MCETRCCTRL` reader"]
pub type R = crate::R<McetrcctrlSpec>;
#[doc = "Register `MCETRCCTRL` writer"]
pub type W = crate::W<McetrcctrlSpec>;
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
    pub fn send(&mut self) -> SendW<'_, McetrcctrlSpec> {
        SendW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`mcetrcctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcetrcctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McetrcctrlSpec;
impl crate::RegisterSpec for McetrcctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcetrcctrl::R`](R) reader structure"]
impl crate::Readable for McetrcctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`mcetrcctrl::W`](W) writer structure"]
impl crate::Writable for McetrcctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCETRCCTRL to value 0"]
impl crate::Resettable for McetrcctrlSpec {}
