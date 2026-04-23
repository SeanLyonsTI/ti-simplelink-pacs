#[doc = "Register `CTL` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `CTL` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Swaps the logical to physical bank mapping. This bit has no effect if CTL.SPLMODE is 0 and is writable ony when CTL.SWAPLOCK is 0\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swap {
    #[doc = "1: Bank is swapped"]
    Swaped = 1,
    #[doc = "0: Bank is not swapped"]
    Noswap = 0,
}
impl From<Swap> for bool {
    #[inline(always)]
    fn from(variant: Swap) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SWAP` reader - Swaps the logical to physical bank mapping. This bit has no effect if CTL.SPLMODE is 0 and is writable ony when CTL.SWAPLOCK is 0"]
pub type SwapR = crate::BitReader<Swap>;
impl SwapR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Swap {
        match self.bits {
            true => Swap::Swaped,
            false => Swap::Noswap,
        }
    }
    #[doc = "Bank is swapped"]
    #[inline(always)]
    pub fn is_swaped(&self) -> bool {
        *self == Swap::Swaped
    }
    #[doc = "Bank is not swapped"]
    #[inline(always)]
    pub fn is_noswap(&self) -> bool {
        *self == Swap::Noswap
    }
}
#[doc = "Field `SWAP` writer - Swaps the logical to physical bank mapping. This bit has no effect if CTL.SPLMODE is 0 and is writable ony when CTL.SWAPLOCK is 0"]
pub type SwapW<'a, REG> = crate::BitWriter<'a, REG, Swap>;
impl<'a, REG> SwapW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Bank is swapped"]
    #[inline(always)]
    pub fn swaped(self) -> &'a mut crate::W<REG> {
        self.variant(Swap::Swaped)
    }
    #[doc = "Bank is not swapped"]
    #[inline(always)]
    pub fn noswap(self) -> &'a mut crate::W<REG> {
        self.variant(Swap::Noswap)
    }
}
#[doc = "Swap Lock. If set, CTL.SWAP bit is blocked for writing. This bit is sticky 1\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swaplock {
    #[doc = "1: Locked"]
    Lock = 1,
    #[doc = "0: Unlocked"]
    Unlock = 0,
}
impl From<Swaplock> for bool {
    #[inline(always)]
    fn from(variant: Swaplock) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SWAPLOCK` reader - Swap Lock. If set, CTL.SWAP bit is blocked for writing. This bit is sticky 1"]
pub type SwaplockR = crate::BitReader<Swaplock>;
impl SwaplockR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Swaplock {
        match self.bits {
            true => Swaplock::Lock,
            false => Swaplock::Unlock,
        }
    }
    #[doc = "Locked"]
    #[inline(always)]
    pub fn is_lock(&self) -> bool {
        *self == Swaplock::Lock
    }
    #[doc = "Unlocked"]
    #[inline(always)]
    pub fn is_unlock(&self) -> bool {
        *self == Swaplock::Unlock
    }
}
#[doc = "Field `SWAPLOCK` writer - Swap Lock. If set, CTL.SWAP bit is blocked for writing. This bit is sticky 1"]
pub type SwaplockW<'a, REG> = crate::BitWriter<'a, REG, Swaplock>;
impl<'a, REG> SwaplockW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Locked"]
    #[inline(always)]
    pub fn lock(self) -> &'a mut crate::W<REG> {
        self.variant(Swaplock::Lock)
    }
    #[doc = "Unlocked"]
    #[inline(always)]
    pub fn unlock(self) -> &'a mut crate::W<REG> {
        self.variant(Swaplock::Unlock)
    }
}
impl R {
    #[doc = "Bit 0 - Swaps the logical to physical bank mapping. This bit has no effect if CTL.SPLMODE is 0 and is writable ony when CTL.SWAPLOCK is 0"]
    #[inline(always)]
    pub fn swap(&self) -> SwapR {
        SwapR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 31 - Swap Lock. If set, CTL.SWAP bit is blocked for writing. This bit is sticky 1"]
    #[inline(always)]
    pub fn swaplock(&self) -> SwaplockR {
        SwaplockR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Swaps the logical to physical bank mapping. This bit has no effect if CTL.SPLMODE is 0 and is writable ony when CTL.SWAPLOCK is 0"]
    #[inline(always)]
    #[must_use]
    pub fn swap(&mut self) -> SwapW<CtlSpec> {
        SwapW::new(self, 0)
    }
    #[doc = "Bit 31 - Swap Lock. If set, CTL.SWAP bit is blocked for writing. This bit is sticky 1"]
    #[inline(always)]
    #[must_use]
    pub fn swaplock(&mut self) -> SwaplockW<CtlSpec> {
        SwaplockW::new(self, 31)
    }
}
#[doc = "Control Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CTL to value 0"]
impl crate::Resettable for CtlSpec {
    const RESET_VALUE: u32 = 0;
}
