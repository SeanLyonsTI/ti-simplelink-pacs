#[doc = "Register `LFINCOVR` reader"]
pub type R = crate::R<LfincovrSpec>;
#[doc = "Register `LFINCOVR` writer"]
pub type W = crate::W<LfincovrSpec>;
#[doc = "Field `LFINC` reader - LF increment value This value is used when OVERRIDE is set to 1. Otherwise the value is calculated automatically. The current LFINC value can be read from \\[CKM.LFCLKSTAT.LFINC\\]."]
pub type LfincR = crate::FieldReader<u32>;
#[doc = "Field `LFINC` writer - LF increment value This value is used when OVERRIDE is set to 1. Otherwise the value is calculated automatically. The current LFINC value can be read from \\[CKM.LFCLKSTAT.LFINC\\]."]
pub type LfincW<'a, REG> = crate::FieldWriter<'a, REG, 22, u32>;
#[doc = "Field `OVERRIDE` reader - Override LF increment Use the value provided in LFINC instead of the value calculated by Hardware."]
pub type OverrideR = crate::BitReader;
#[doc = "Field `OVERRIDE` writer - Override LF increment Use the value provided in LFINC instead of the value calculated by Hardware."]
pub type OverrideW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:21 - LF increment value This value is used when OVERRIDE is set to 1. Otherwise the value is calculated automatically. The current LFINC value can be read from \\[CKM.LFCLKSTAT.LFINC\\]."]
    #[inline(always)]
    pub fn lfinc(&self) -> LfincR {
        LfincR::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bit 31 - Override LF increment Use the value provided in LFINC instead of the value calculated by Hardware."]
    #[inline(always)]
    pub fn override_(&self) -> OverrideR {
        OverrideR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:21 - LF increment value This value is used when OVERRIDE is set to 1. Otherwise the value is calculated automatically. The current LFINC value can be read from \\[CKM.LFCLKSTAT.LFINC\\]."]
    #[inline(always)]
    pub fn lfinc(&mut self) -> LfincW<'_, LfincovrSpec> {
        LfincW::new(self, 0)
    }
    #[doc = "Bit 31 - Override LF increment Use the value provided in LFINC instead of the value calculated by Hardware."]
    #[inline(always)]
    pub fn override_(&mut self) -> OverrideW<'_, LfincovrSpec> {
        OverrideW::new(self, 31)
    }
}
#[doc = "Low frequency time increment override control\n\nYou can [`read`](crate::Reg::read) this register and get [`lfincovr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lfincovr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LfincovrSpec;
impl crate::RegisterSpec for LfincovrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lfincovr::R`](R) reader structure"]
impl crate::Readable for LfincovrSpec {}
#[doc = "`write(|w| ..)` method takes [`lfincovr::W`](W) writer structure"]
impl crate::Writable for LfincovrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LFINCOVR to value 0"]
impl crate::Resettable for LfincovrSpec {}
