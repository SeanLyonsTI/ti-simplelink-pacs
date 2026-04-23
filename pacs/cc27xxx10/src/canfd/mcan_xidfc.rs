#[doc = "Register `MCAN_XIDFC` reader"]
pub type R = crate::R<McanXidfcSpec>;
#[doc = "Register `MCAN_XIDFC` writer"]
pub type W = crate::W<McanXidfcSpec>;
#[doc = "Field `FLESA` reader - Filter List Extended Start Address. Start address of extended Message ID filter list (32-bit word address). Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
pub type FlesaR = crate::FieldReader<u16>;
#[doc = "Field `FLESA` writer - Filter List Extended Start Address. Start address of extended Message ID filter list (32-bit word address). Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
pub type FlesaW<'a, REG> = crate::FieldWriter<'a, REG, 14, u16>;
#[doc = "Field `LSE` reader - List Size Extended 0 No extended Message ID filter 1-64 Number of extended Message ID filter elements $gt;64 Values greater than 64 are interpreted as 64 Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
pub type LseR = crate::FieldReader;
#[doc = "Field `LSE` writer - List Size Extended 0 No extended Message ID filter 1-64 Number of extended Message ID filter elements $gt;64 Values greater than 64 are interpreted as 64 Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
pub type LseW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
impl R {
    #[doc = "Bits 2:15 - Filter List Extended Start Address. Start address of extended Message ID filter list (32-bit word address). Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
    #[inline(always)]
    pub fn flesa(&self) -> FlesaR {
        FlesaR::new(((self.bits >> 2) & 0x3fff) as u16)
    }
    #[doc = "Bits 16:22 - List Size Extended 0 No extended Message ID filter 1-64 Number of extended Message ID filter elements $gt;64 Values greater than 64 are interpreted as 64 Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
    #[inline(always)]
    pub fn lse(&self) -> LseR {
        LseR::new(((self.bits >> 16) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bits 2:15 - Filter List Extended Start Address. Start address of extended Message ID filter list (32-bit word address). Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
    #[inline(always)]
    #[must_use]
    pub fn flesa(&mut self) -> FlesaW<McanXidfcSpec> {
        FlesaW::new(self, 2)
    }
    #[doc = "Bits 16:22 - List Size Extended 0 No extended Message ID filter 1-64 Number of extended Message ID filter elements $gt;64 Values greater than 64 are interpreted as 64 Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
    #[inline(always)]
    #[must_use]
    pub fn lse(&mut self) -> LseW<McanXidfcSpec> {
        LseW::new(self, 16)
    }
}
#[doc = "MCAN Extended ID Filter Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_xidfc::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_xidfc::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanXidfcSpec;
impl crate::RegisterSpec for McanXidfcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcan_xidfc::R`](R) reader structure"]
impl crate::Readable for McanXidfcSpec {}
#[doc = "`write(|w| ..)` method takes [`mcan_xidfc::W`](W) writer structure"]
impl crate::Writable for McanXidfcSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCAN_XIDFC to value 0"]
impl crate::Resettable for McanXidfcSpec {
    const RESET_VALUE: u32 = 0;
}
