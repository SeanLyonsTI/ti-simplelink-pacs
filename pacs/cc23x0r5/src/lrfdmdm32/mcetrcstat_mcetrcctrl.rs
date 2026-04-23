#[doc = "Register `MCETRCSTAT_MCETRCCTRL` reader"]
pub type R = crate::R<McetrcstatMcetrcctrlSpec>;
#[doc = "Register `MCETRCSTAT_MCETRCCTRL` writer"]
pub type W = crate::W<McetrcstatMcetrcctrlSpec>;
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
#[doc = "Field `SEND` reader - Internal. Only to be used through TI provided API."]
pub type SendR = crate::BitReader<Send>;
impl SendR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Send {
        match self.bits {
            true => Send::One,
            false => Send::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Send::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Send::Zero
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
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Busy> for bool {
    #[inline(always)]
    fn from(variant: Busy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSY` reader - Internal. Only to be used through TI provided API."]
pub type BusyR = crate::BitReader<Busy>;
impl BusyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Busy {
        match self.bits {
            true => Busy::One,
            false => Busy::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Busy::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Busy::Zero
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn send(&self) -> SendR {
        SendR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn send(&mut self) -> SendW<McetrcstatMcetrcctrlSpec> {
        SendW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcetrcstat_mcetrcctrl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcetrcstat_mcetrcctrl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McetrcstatMcetrcctrlSpec;
impl crate::RegisterSpec for McetrcstatMcetrcctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcetrcstat_mcetrcctrl::R`](R) reader structure"]
impl crate::Readable for McetrcstatMcetrcctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`mcetrcstat_mcetrcctrl::W`](W) writer structure"]
impl crate::Writable for McetrcstatMcetrcctrlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCETRCSTAT_MCETRCCTRL to value 0"]
impl crate::Resettable for McetrcstatMcetrcctrlSpec {
    const RESET_VALUE: u32 = 0;
}
