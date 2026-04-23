#[doc = "Register `MCAN_TXEFA` reader"]
pub type R = crate::R<McanTxefaSpec>;
#[doc = "Register `MCAN_TXEFA` writer"]
pub type W = crate::W<McanTxefaSpec>;
#[doc = "Field `EFAI` reader - Event FIFO Acknowledge Index. After the Host has read an element or a sequence of elements from the Tx Event FIFO it has to write the index of the last element read from Tx Event FIFO to EFAI. This will set the Tx Event FIFO Get Index TXEFS.EFGI to EFAI + 1 and update the Event FIFO Fill Level TXEFS.EFFL."]
pub type EfaiR = crate::FieldReader;
#[doc = "Field `EFAI` writer - Event FIFO Acknowledge Index. After the Host has read an element or a sequence of elements from the Tx Event FIFO it has to write the index of the last element read from Tx Event FIFO to EFAI. This will set the Tx Event FIFO Get Index TXEFS.EFGI to EFAI + 1 and update the Event FIFO Fill Level TXEFS.EFFL."]
pub type EfaiW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - Event FIFO Acknowledge Index. After the Host has read an element or a sequence of elements from the Tx Event FIFO it has to write the index of the last element read from Tx Event FIFO to EFAI. This will set the Tx Event FIFO Get Index TXEFS.EFGI to EFAI + 1 and update the Event FIFO Fill Level TXEFS.EFFL."]
    #[inline(always)]
    pub fn efai(&self) -> EfaiR {
        EfaiR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - Event FIFO Acknowledge Index. After the Host has read an element or a sequence of elements from the Tx Event FIFO it has to write the index of the last element read from Tx Event FIFO to EFAI. This will set the Tx Event FIFO Get Index TXEFS.EFGI to EFAI + 1 and update the Event FIFO Fill Level TXEFS.EFFL."]
    #[inline(always)]
    #[must_use]
    pub fn efai(&mut self) -> EfaiW<McanTxefaSpec> {
        EfaiW::new(self, 0)
    }
}
#[doc = "MCAN Tx Event FIFO Acknowledge\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txefa::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_txefa::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanTxefaSpec;
impl crate::RegisterSpec for McanTxefaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcan_txefa::R`](R) reader structure"]
impl crate::Readable for McanTxefaSpec {}
#[doc = "`write(|w| ..)` method takes [`mcan_txefa::W`](W) writer structure"]
impl crate::Writable for McanTxefaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCAN_TXEFA to value 0"]
impl crate::Resettable for McanTxefaSpec {
    const RESET_VALUE: u32 = 0;
}
