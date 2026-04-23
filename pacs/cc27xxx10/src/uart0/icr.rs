#[doc = "Register `ICR` writer"]
pub type W = crate::W<IcrSpec>;
#[doc = "Field `CTSM` writer - Clear to Send (CTS) modem interrupt clear: Writing 1 to this field clears the clear to send interrupt (RIS.CTS). Writing 0 has no effect."]
pub type CtsmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX` writer - Receive interrupt clear: Writing 1 to this field clears the receive interrupt (RIS.RX). Writing 0 has no effect."]
pub type RxW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX` writer - Transmit interrupt clear: Writing 1 to this field clears the transmit interrupt (RIS.TX). Writing 0 has no effect."]
pub type TxW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RT` writer - Receive timeout interrupt clear: Writing 1 to this field clears the receive timeout interrupt (RIS.RT). Writing 0 has no effect."]
pub type RtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FE` writer - Framing error interrupt clear: Writing 1 to this field clears the framing error interrupt (RIS.FE). Writing 0 has no effect."]
pub type FeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PE` writer - Parity error interrupt clear: Writing 1 to this field clears the parity error interrupt (RIS.PE). Writing 0 has no effect."]
pub type PeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BE` writer - Break error interrupt clear: Writing 1 to this field clears the break error interrupt (RIS.BE). Writing 0 has no effect."]
pub type BeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OE` writer - Overrun error interrupt clear: Writing 1 to this field clears the overrun error interrupt (RIS.OE). Writing 0 has no effect."]
pub type OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EOT` writer - End of Transmission interrupt clear: Writing 1 to this field clears the End of Transmission interrupt (RIS.EOT). Writing 0 has no effect."]
pub type EotW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXDMADONE` writer - TX DMA Done interrupt clear: Writing 1 to this field clears the TX DMA done interrupt (RIS.TXDMADONE). Writing 0 has no effect."]
pub type TxdmadoneW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RXDMADONE` writer - RX DMA Done interrupt clear: Writing 1 to this field clears the RX DMA done interrupt (RIS.RXDMADONE). Writing 0 has no effect."]
pub type RxdmadoneW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LINBRK` writer - LIN BRK field detected interrupt clear: Writing 1 to this field clears the rxdma done interrupt (RIS.LINBRK). Writing 0 has no effect."]
pub type LinbrkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LINBRKTOE` writer - LIN BRK field timeout interrupt clear: Writing 1 to this field clears the rxdma done interrupt (RIS.LINBRKTOE). Writing 0 has no effect."]
pub type LinbrktoeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LINSYNCTOE` writer - LIN SYNC timeout interrupt clear: Writing 1 to this field clears the rxdma done interrupt (RIS.LINSYNCTOE). Writing 0 has no effect."]
pub type LinsynctoeW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 1 - Clear to Send (CTS) modem interrupt clear: Writing 1 to this field clears the clear to send interrupt (RIS.CTS). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn ctsm(&mut self) -> CtsmW<IcrSpec> {
        CtsmW::new(self, 1)
    }
    #[doc = "Bit 4 - Receive interrupt clear: Writing 1 to this field clears the receive interrupt (RIS.RX). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn rx(&mut self) -> RxW<IcrSpec> {
        RxW::new(self, 4)
    }
    #[doc = "Bit 5 - Transmit interrupt clear: Writing 1 to this field clears the transmit interrupt (RIS.TX). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn tx(&mut self) -> TxW<IcrSpec> {
        TxW::new(self, 5)
    }
    #[doc = "Bit 6 - Receive timeout interrupt clear: Writing 1 to this field clears the receive timeout interrupt (RIS.RT). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn rt(&mut self) -> RtW<IcrSpec> {
        RtW::new(self, 6)
    }
    #[doc = "Bit 7 - Framing error interrupt clear: Writing 1 to this field clears the framing error interrupt (RIS.FE). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn fe(&mut self) -> FeW<IcrSpec> {
        FeW::new(self, 7)
    }
    #[doc = "Bit 8 - Parity error interrupt clear: Writing 1 to this field clears the parity error interrupt (RIS.PE). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn pe(&mut self) -> PeW<IcrSpec> {
        PeW::new(self, 8)
    }
    #[doc = "Bit 9 - Break error interrupt clear: Writing 1 to this field clears the break error interrupt (RIS.BE). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn be(&mut self) -> BeW<IcrSpec> {
        BeW::new(self, 9)
    }
    #[doc = "Bit 10 - Overrun error interrupt clear: Writing 1 to this field clears the overrun error interrupt (RIS.OE). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn oe(&mut self) -> OeW<IcrSpec> {
        OeW::new(self, 10)
    }
    #[doc = "Bit 11 - End of Transmission interrupt clear: Writing 1 to this field clears the End of Transmission interrupt (RIS.EOT). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn eot(&mut self) -> EotW<IcrSpec> {
        EotW::new(self, 11)
    }
    #[doc = "Bit 12 - TX DMA Done interrupt clear: Writing 1 to this field clears the TX DMA done interrupt (RIS.TXDMADONE). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn txdmadone(&mut self) -> TxdmadoneW<IcrSpec> {
        TxdmadoneW::new(self, 12)
    }
    #[doc = "Bit 13 - RX DMA Done interrupt clear: Writing 1 to this field clears the RX DMA done interrupt (RIS.RXDMADONE). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn rxdmadone(&mut self) -> RxdmadoneW<IcrSpec> {
        RxdmadoneW::new(self, 13)
    }
    #[doc = "Bit 14 - LIN BRK field detected interrupt clear: Writing 1 to this field clears the rxdma done interrupt (RIS.LINBRK). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn linbrk(&mut self) -> LinbrkW<IcrSpec> {
        LinbrkW::new(self, 14)
    }
    #[doc = "Bit 15 - LIN BRK field timeout interrupt clear: Writing 1 to this field clears the rxdma done interrupt (RIS.LINBRKTOE). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn linbrktoe(&mut self) -> LinbrktoeW<IcrSpec> {
        LinbrktoeW::new(self, 15)
    }
    #[doc = "Bit 16 - LIN SYNC timeout interrupt clear: Writing 1 to this field clears the rxdma done interrupt (RIS.LINSYNCTOE). Writing 0 has no effect."]
    #[inline(always)]
    #[must_use]
    pub fn linsynctoe(&mut self) -> LinsynctoeW<IcrSpec> {
        LinsynctoeW::new(self, 16)
    }
}
#[doc = "Interrupt Clear On a write of 1, the corresponding interrupt is cleared. A write of 0 has no effect.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`icr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcrSpec;
impl crate::RegisterSpec for IcrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`icr::W`](W) writer structure"]
impl crate::Writable for IcrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ICR to value 0"]
impl crate::Resettable for IcrSpec {
    const RESET_VALUE: u32 = 0;
}
