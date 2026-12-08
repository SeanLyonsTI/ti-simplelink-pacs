#[doc = "Register `SYST_CVR` reader"]
pub type R = crate::R<SystCvrSpec>;
#[doc = "Register `SYST_CVR` writer"]
pub type W = crate::W<SystCvrSpec>;
#[doc = "Field `CURRENT` writer - Reads the current value of the SysTick counter. A write of any value clears the field to 0, and also clears the SYST_CSR.COUNTFLAG bit to 0."]
pub type CurrentW<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
#[doc = "Field `RES24` reader - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
pub type Res24R = crate::FieldReader;
impl R {
    #[doc = "Bits 24:31 - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
    #[inline(always)]
    pub fn res24(&self) -> Res24R {
        Res24R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:23 - Reads the current value of the SysTick counter. A write of any value clears the field to 0, and also clears the SYST_CSR.COUNTFLAG bit to 0."]
    #[inline(always)]
    pub fn current(&mut self) -> CurrentW<'_, SystCvrSpec> {
        CurrentW::new(self, 0)
    }
}
#[doc = "Contains the current value of the SysTick counter\n\nYou can [`read`](crate::Reg::read) this register and get [`syst_cvr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`syst_cvr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystCvrSpec;
impl crate::RegisterSpec for SystCvrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syst_cvr::R`](R) reader structure"]
impl crate::Readable for SystCvrSpec {}
#[doc = "`write(|w| ..)` method takes [`syst_cvr::W`](W) writer structure"]
impl crate::Writable for SystCvrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYST_CVR to value 0"]
impl crate::Resettable for SystCvrSpec {}
