#[doc = "Register `LFINCCTL2` reader"]
pub type R = crate::R<Lfincctl2Spec>;
#[doc = "Register `LFINCCTL2` writer"]
pub type W = crate::W<Lfincctl2Spec>;
#[doc = "Field `GEARREDCNT` reader - Specifies the number by which gear should be reduced post standby exit"]
pub type GearredcntR = crate::FieldReader;
#[doc = "Field `GEARREDCNT` writer - Specifies the number by which gear should be reduced post standby exit"]
pub type GearredcntW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `GEARRSTRTLIM` reader - Specifies the number of times gear could be restarted before raising an interrupt. It has no impact on the number of times gear can be reduced. A value of 0 indicates that the interrupt mechanism is disabled"]
pub type GearrstrtlimR = crate::FieldReader;
#[doc = "Field `GEARRSTRTLIM` writer - Specifies the number of times gear could be restarted before raising an interrupt. It has no impact on the number of times gear can be reduced. A value of 0 indicates that the interrupt mechanism is disabled"]
pub type GearrstrtlimW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `ADJUSTLFINC` reader - Adjusts LFINC while transitioning from fake to real LF clock if necessary. For the adjustment to happen, tracking loop must be running."]
pub type AdjustlfincR = crate::BitReader;
#[doc = "Field `ADJUSTLFINC` writer - Adjusts LFINC while transitioning from fake to real LF clock if necessary. For the adjustment to happen, tracking loop must be running."]
pub type AdjustlfincW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3 - Specifies the number by which gear should be reduced post standby exit"]
    #[inline(always)]
    pub fn gearredcnt(&self) -> GearredcntR {
        GearredcntR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:9 - Specifies the number of times gear could be restarted before raising an interrupt. It has no impact on the number of times gear can be reduced. A value of 0 indicates that the interrupt mechanism is disabled"]
    #[inline(always)]
    pub fn gearrstrtlim(&self) -> GearrstrtlimR {
        GearrstrtlimR::new(((self.bits >> 4) & 0x3f) as u8)
    }
    #[doc = "Bit 31 - Adjusts LFINC while transitioning from fake to real LF clock if necessary. For the adjustment to happen, tracking loop must be running."]
    #[inline(always)]
    pub fn adjustlfinc(&self) -> AdjustlfincR {
        AdjustlfincR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - Specifies the number by which gear should be reduced post standby exit"]
    #[inline(always)]
    #[must_use]
    pub fn gearredcnt(&mut self) -> GearredcntW<Lfincctl2Spec> {
        GearredcntW::new(self, 0)
    }
    #[doc = "Bits 4:9 - Specifies the number of times gear could be restarted before raising an interrupt. It has no impact on the number of times gear can be reduced. A value of 0 indicates that the interrupt mechanism is disabled"]
    #[inline(always)]
    #[must_use]
    pub fn gearrstrtlim(&mut self) -> GearrstrtlimW<Lfincctl2Spec> {
        GearrstrtlimW::new(self, 4)
    }
    #[doc = "Bit 31 - Adjusts LFINC while transitioning from fake to real LF clock if necessary. For the adjustment to happen, tracking loop must be running."]
    #[inline(always)]
    #[must_use]
    pub fn adjustlfinc(&mut self) -> AdjustlfincW<Lfincctl2Spec> {
        AdjustlfincW::new(self, 31)
    }
}
#[doc = "Low frequency time increment control-2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfincctl2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfincctl2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Lfincctl2Spec;
impl crate::RegisterSpec for Lfincctl2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lfincctl2::R`](R) reader structure"]
impl crate::Readable for Lfincctl2Spec {}
#[doc = "`write(|w| ..)` method takes [`lfincctl2::W`](W) writer structure"]
impl crate::Writable for Lfincctl2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LFINCCTL2 to value 0x02"]
impl crate::Resettable for Lfincctl2Spec {
    const RESET_VALUE: u32 = 0x02;
}
