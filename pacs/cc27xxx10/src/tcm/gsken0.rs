#[doc = "Register `GSKEN0` reader"]
pub type R = crate::R<Gsken0Spec>;
#[doc = "Register `GSKEN0` writer"]
pub type W = crate::W<Gsken0Spec>;
#[doc = "Field `EN` reader - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\]
= DMA initiator gasket enable \\[1\\]
= I2S initiator gasket enable \\[2\\]
= HSM initiator gasket enable \\[3\\]
= Radio target gasket enable \\[4\\]
= AES target gasket enable \\[5\\]
= I2S target gasket enable \\[6\\]
= PDM target gasket enable \\[7\\]
= AFA target gasket enable \\[8\\]
= DMA target gasket enable \\[9\\]
= CANFD target gasket enable \\[10\\]
= APU target gasket enable \\[11\\]
= APURAM target gasket enable \\[12\\]
= GPIO target gasket enable \\[13\\]
= SYSTIMER target gasket enable \\[14\\]
= UART0 target gasket enable \\[15\\]
= UART1 target gasket enable \\[16\\]
= SPI0 target gasket enable \\[17\\]
= SPI1 target gasket enable \\[18\\]
= I2C0 target gasket enable \\[19\\]
= EVTSVT target gasket enable \\[20\\]
= ADC target gasket enable \\[21\\]
= MICADC target gasket enable \\[22\\]
= MICPGA target gasket enable \\[23\\]
= CLKCTRL target gasket enable"]
pub type EnR = crate::FieldReader<u32>;
#[doc = "Field `EN` writer - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\]
= DMA initiator gasket enable \\[1\\]
= I2S initiator gasket enable \\[2\\]
= HSM initiator gasket enable \\[3\\]
= Radio target gasket enable \\[4\\]
= AES target gasket enable \\[5\\]
= I2S target gasket enable \\[6\\]
= PDM target gasket enable \\[7\\]
= AFA target gasket enable \\[8\\]
= DMA target gasket enable \\[9\\]
= CANFD target gasket enable \\[10\\]
= APU target gasket enable \\[11\\]
= APURAM target gasket enable \\[12\\]
= GPIO target gasket enable \\[13\\]
= SYSTIMER target gasket enable \\[14\\]
= UART0 target gasket enable \\[15\\]
= UART1 target gasket enable \\[16\\]
= SPI0 target gasket enable \\[17\\]
= SPI1 target gasket enable \\[18\\]
= I2C0 target gasket enable \\[19\\]
= EVTSVT target gasket enable \\[20\\]
= ADC target gasket enable \\[21\\]
= MICADC target gasket enable \\[22\\]
= MICPGA target gasket enable \\[23\\]
= CLKCTRL target gasket enable"]
pub type EnW<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
#[doc = "Field `PAR` reader - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(GSKEN0\\[7:0\\]) PAR\\[30\\]
= ~XOR(GSKEN0\\[15:8\\]) PAR\\[31\\]
= ~XOR(GSKEN0\\[23:16\\])"]
pub type ParR = crate::FieldReader;
#[doc = "Field `PAR` writer - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(GSKEN0\\[7:0\\]) PAR\\[30\\]
= ~XOR(GSKEN0\\[15:8\\]) PAR\\[31\\]
= ~XOR(GSKEN0\\[23:16\\])"]
pub type ParW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:23 - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\]
= DMA initiator gasket enable \\[1\\]
= I2S initiator gasket enable \\[2\\]
= HSM initiator gasket enable \\[3\\]
= Radio target gasket enable \\[4\\]
= AES target gasket enable \\[5\\]
= I2S target gasket enable \\[6\\]
= PDM target gasket enable \\[7\\]
= AFA target gasket enable \\[8\\]
= DMA target gasket enable \\[9\\]
= CANFD target gasket enable \\[10\\]
= APU target gasket enable \\[11\\]
= APURAM target gasket enable \\[12\\]
= GPIO target gasket enable \\[13\\]
= SYSTIMER target gasket enable \\[14\\]
= UART0 target gasket enable \\[15\\]
= UART1 target gasket enable \\[16\\]
= SPI0 target gasket enable \\[17\\]
= SPI1 target gasket enable \\[18\\]
= I2C0 target gasket enable \\[19\\]
= EVTSVT target gasket enable \\[20\\]
= ADC target gasket enable \\[21\\]
= MICADC target gasket enable \\[22\\]
= MICPGA target gasket enable \\[23\\]
= CLKCTRL target gasket enable"]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 29:31 - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(GSKEN0\\[7:0\\]) PAR\\[30\\]
= ~XOR(GSKEN0\\[15:8\\]) PAR\\[31\\]
= ~XOR(GSKEN0\\[23:16\\])"]
    #[inline(always)]
    pub fn par(&self) -> ParR {
        ParR::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:23 - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\]
= DMA initiator gasket enable \\[1\\]
= I2S initiator gasket enable \\[2\\]
= HSM initiator gasket enable \\[3\\]
= Radio target gasket enable \\[4\\]
= AES target gasket enable \\[5\\]
= I2S target gasket enable \\[6\\]
= PDM target gasket enable \\[7\\]
= AFA target gasket enable \\[8\\]
= DMA target gasket enable \\[9\\]
= CANFD target gasket enable \\[10\\]
= APU target gasket enable \\[11\\]
= APURAM target gasket enable \\[12\\]
= GPIO target gasket enable \\[13\\]
= SYSTIMER target gasket enable \\[14\\]
= UART0 target gasket enable \\[15\\]
= UART1 target gasket enable \\[16\\]
= SPI0 target gasket enable \\[17\\]
= SPI1 target gasket enable \\[18\\]
= I2C0 target gasket enable \\[19\\]
= EVTSVT target gasket enable \\[20\\]
= ADC target gasket enable \\[21\\]
= MICADC target gasket enable \\[22\\]
= MICPGA target gasket enable \\[23\\]
= CLKCTRL target gasket enable"]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<Gsken0Spec> {
        EnW::new(self, 0)
    }
    #[doc = "Bits 29:31 - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(GSKEN0\\[7:0\\]) PAR\\[30\\]
= ~XOR(GSKEN0\\[15:8\\]) PAR\\[31\\]
= ~XOR(GSKEN0\\[23:16\\])"]
    #[inline(always)]
    #[must_use]
    pub fn par(&mut self) -> ParW<Gsken0Spec> {
        ParW::new(self, 29)
    }
}
#[doc = "This register is used to store gasket configuration. This register is protected by odd parity bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gsken0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gsken0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gsken0Spec;
impl crate::RegisterSpec for Gsken0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gsken0::R`](R) reader structure"]
impl crate::Readable for Gsken0Spec {}
#[doc = "`write(|w| ..)` method takes [`gsken0::W`](W) writer structure"]
impl crate::Writable for Gsken0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets GSKEN0 to value 0xc0ff_fff8"]
impl crate::Resettable for Gsken0Spec {
    const RESET_VALUE: u32 = 0xc0ff_fff8;
}
