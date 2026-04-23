#[doc = "Register `SYST_RVR` reader"]
pub type R = crate::R<SystRvrSpec>;
#[doc = "Register `SYST_RVR` writer"]
pub type W = crate::W<SystRvrSpec>;
#[doc = "Field `RELOAD` reader - Value to load into the SYST_CVR when the counter is enabled and when it reaches 0"]
pub type ReloadR = crate::FieldReader<u32>;
#[doc = "Field `RELOAD` writer - Value to load into the SYST_CVR when the counter is enabled and when it reaches 0"]
pub type ReloadW<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
#[doc = "Field `RES24` reader - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
pub type Res24R = crate::FieldReader;
impl R {
    #[doc = "Bits 0:23 - Value to load into the SYST_CVR when the counter is enabled and when it reaches 0"]
    #[inline(always)]
    pub fn reload(&self) -> ReloadR {
        ReloadR::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 24:31 - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
    #[inline(always)]
    pub fn res24(&self) -> Res24R {
        Res24R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:23 - Value to load into the SYST_CVR when the counter is enabled and when it reaches 0"]
    #[inline(always)]
    #[must_use]
    pub fn reload(&mut self) -> ReloadW<SystRvrSpec> {
        ReloadW::new(self, 0)
    }
}
#[doc = "Specifies the SysTick timer counter reload value\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`syst_rvr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`syst_rvr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystRvrSpec;
impl crate::RegisterSpec for SystRvrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syst_rvr::R`](R) reader structure"]
impl crate::Readable for SystRvrSpec {}
#[doc = "`write(|w| ..)` method takes [`syst_rvr::W`](W) writer structure"]
impl crate::Writable for SystRvrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SYST_RVR to value 0"]
impl crate::Resettable for SystRvrSpec {
    const RESET_VALUE: u32 = 0;
}
