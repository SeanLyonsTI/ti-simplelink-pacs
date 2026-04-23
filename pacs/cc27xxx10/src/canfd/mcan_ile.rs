#[doc = "Register `MCAN_ILE` reader"]
pub type R = crate::R<McanIleSpec>;
#[doc = "Register `MCAN_ILE` writer"]
pub type W = crate::W<McanIleSpec>;
#[doc = "Field `EINT0` reader - Enable Interrupt Line 0 0 Interrupt Line 0 is disabled 1 Interrupt Line 0 is enabled"]
pub type Eint0R = crate::BitReader;
#[doc = "Field `EINT0` writer - Enable Interrupt Line 0 0 Interrupt Line 0 is disabled 1 Interrupt Line 0 is enabled"]
pub type Eint0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EINT1` reader - Enable Interrupt Line 1 0 Interrupt Line 1 is disabled 1 Interrupt Line 1 is enabled"]
pub type Eint1R = crate::BitReader;
#[doc = "Field `EINT1` writer - Enable Interrupt Line 1 0 Interrupt Line 1 is disabled 1 Interrupt Line 1 is enabled"]
pub type Eint1W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Enable Interrupt Line 0 0 Interrupt Line 0 is disabled 1 Interrupt Line 0 is enabled"]
    #[inline(always)]
    pub fn eint0(&self) -> Eint0R {
        Eint0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enable Interrupt Line 1 0 Interrupt Line 1 is disabled 1 Interrupt Line 1 is enabled"]
    #[inline(always)]
    pub fn eint1(&self) -> Eint1R {
        Eint1R::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enable Interrupt Line 0 0 Interrupt Line 0 is disabled 1 Interrupt Line 0 is enabled"]
    #[inline(always)]
    #[must_use]
    pub fn eint0(&mut self) -> Eint0W<McanIleSpec> {
        Eint0W::new(self, 0)
    }
    #[doc = "Bit 1 - Enable Interrupt Line 1 0 Interrupt Line 1 is disabled 1 Interrupt Line 1 is enabled"]
    #[inline(always)]
    #[must_use]
    pub fn eint1(&mut self) -> Eint1W<McanIleSpec> {
        Eint1W::new(self, 1)
    }
}
#[doc = "MCAN Interrupt Line Enable\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_ile::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_ile::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanIleSpec;
impl crate::RegisterSpec for McanIleSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcan_ile::R`](R) reader structure"]
impl crate::Readable for McanIleSpec {}
#[doc = "`write(|w| ..)` method takes [`mcan_ile::W`](W) writer structure"]
impl crate::Writable for McanIleSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCAN_ILE to value 0"]
impl crate::Resettable for McanIleSpec {
    const RESET_VALUE: u32 = 0;
}
