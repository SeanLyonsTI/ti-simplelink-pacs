#[doc = "Register `MCAN_RXBC` reader"]
pub type R = crate::R<McanRxbcSpec>;
#[doc = "Register `MCAN_RXBC` writer"]
pub type W = crate::W<McanRxbcSpec>;
#[doc = "Field `RBSA` reader - Rx Buffer Start Address. Configures the start address of the Rx Buffers section in the Message RAM (32-bit word address). +I466"]
pub type RbsaR = crate::FieldReader<u16>;
#[doc = "Field `RBSA` writer - Rx Buffer Start Address. Configures the start address of the Rx Buffers section in the Message RAM (32-bit word address). +I466"]
pub type RbsaW<'a, REG> = crate::FieldWriter<'a, REG, 14, u16>;
impl R {
    #[doc = "Bits 2:15 - Rx Buffer Start Address. Configures the start address of the Rx Buffers section in the Message RAM (32-bit word address). +I466"]
    #[inline(always)]
    pub fn rbsa(&self) -> RbsaR {
        RbsaR::new(((self.bits >> 2) & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Bits 2:15 - Rx Buffer Start Address. Configures the start address of the Rx Buffers section in the Message RAM (32-bit word address). +I466"]
    #[inline(always)]
    #[must_use]
    pub fn rbsa(&mut self) -> RbsaW<McanRxbcSpec> {
        RbsaW::new(self, 2)
    }
}
#[doc = "MCAN Rx Buffer Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_rxbc::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_rxbc::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanRxbcSpec;
impl crate::RegisterSpec for McanRxbcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcan_rxbc::R`](R) reader structure"]
impl crate::Readable for McanRxbcSpec {}
#[doc = "`write(|w| ..)` method takes [`mcan_rxbc::W`](W) writer structure"]
impl crate::Writable for McanRxbcSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCAN_RXBC to value 0"]
impl crate::Resettable for McanRxbcSpec {
    const RESET_VALUE: u32 = 0;
}
