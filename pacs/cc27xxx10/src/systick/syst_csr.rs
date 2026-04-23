#[doc = "Register `SYST_CSR` reader"]
pub type R = crate::R<SystCsrSpec>;
#[doc = "Register `SYST_CSR` writer"]
pub type W = crate::W<SystCsrSpec>;
#[doc = "Field `ENABLE` reader - Indicates the enabled status of the SysTick counter"]
pub type EnableR = crate::BitReader;
#[doc = "Field `ENABLE` writer - Indicates the enabled status of the SysTick counter"]
pub type EnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TICKINT` reader - Indicates whether counting to 0 causes the status of the SysTick exception to change to pending"]
pub type TickintR = crate::BitReader;
#[doc = "Field `TICKINT` writer - Indicates whether counting to 0 causes the status of the SysTick exception to change to pending"]
pub type TickintW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLKSOURCE` reader - Indicates the SysTick clock source"]
pub type ClksourceR = crate::BitReader;
#[doc = "Field `CLKSOURCE` writer - Indicates the SysTick clock source"]
pub type ClksourceW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RES3` reader - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
pub type Res3R = crate::FieldReader<u16>;
#[doc = "Field `COUNTFLAG` reader - Indicates whether the counter has counted to zero since the last read of this register"]
pub type CountflagR = crate::BitReader;
#[doc = "Field `COUNTFLAG` writer - Indicates whether the counter has counted to zero since the last read of this register"]
pub type CountflagW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RES17` reader - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
pub type Res17R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bit 0 - Indicates the enabled status of the SysTick counter"]
    #[inline(always)]
    pub fn enable(&self) -> EnableR {
        EnableR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Indicates whether counting to 0 causes the status of the SysTick exception to change to pending"]
    #[inline(always)]
    pub fn tickint(&self) -> TickintR {
        TickintR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Indicates the SysTick clock source"]
    #[inline(always)]
    pub fn clksource(&self) -> ClksourceR {
        ClksourceR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:15 - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
    #[inline(always)]
    pub fn res3(&self) -> Res3R {
        Res3R::new(((self.bits >> 3) & 0x1fff) as u16)
    }
    #[doc = "Bit 16 - Indicates whether the counter has counted to zero since the last read of this register"]
    #[inline(always)]
    pub fn countflag(&self) -> CountflagR {
        CountflagR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:31 - Software should not rely on the value of a reserved. Writing any other value than the reset value may result in undefined behavior."]
    #[inline(always)]
    pub fn res17(&self) -> Res17R {
        Res17R::new(((self.bits >> 17) & 0x7fff) as u16)
    }
}
impl W {
    #[doc = "Bit 0 - Indicates the enabled status of the SysTick counter"]
    #[inline(always)]
    #[must_use]
    pub fn enable(&mut self) -> EnableW<SystCsrSpec> {
        EnableW::new(self, 0)
    }
    #[doc = "Bit 1 - Indicates whether counting to 0 causes the status of the SysTick exception to change to pending"]
    #[inline(always)]
    #[must_use]
    pub fn tickint(&mut self) -> TickintW<SystCsrSpec> {
        TickintW::new(self, 1)
    }
    #[doc = "Bit 2 - Indicates the SysTick clock source"]
    #[inline(always)]
    #[must_use]
    pub fn clksource(&mut self) -> ClksourceW<SystCsrSpec> {
        ClksourceW::new(self, 2)
    }
    #[doc = "Bit 16 - Indicates whether the counter has counted to zero since the last read of this register"]
    #[inline(always)]
    #[must_use]
    pub fn countflag(&mut self) -> CountflagW<SystCsrSpec> {
        CountflagW::new(self, 16)
    }
}
#[doc = "Controls and provides status date for the SysTick timer\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`syst_csr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`syst_csr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystCsrSpec;
impl crate::RegisterSpec for SystCsrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syst_csr::R`](R) reader structure"]
impl crate::Readable for SystCsrSpec {}
#[doc = "`write(|w| ..)` method takes [`syst_csr::W`](W) writer structure"]
impl crate::Writable for SystCsrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SYST_CSR to value 0"]
impl crate::Resettable for SystCsrSpec {
    const RESET_VALUE: u32 = 0;
}
