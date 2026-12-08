#[doc = "Register `DMACR` reader"]
pub type R = crate::R<DmacrSpec>;
#[doc = "Register `DMACR` writer"]
pub type W = crate::W<DmacrSpec>;
#[doc = "Receive DMA enable. If this bit is set to 1, DMA for the receive FIFO is enabled.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxen {
    #[doc = "1: Enable RX DMA"]
    En = 1,
    #[doc = "0: Disable RX DMA"]
    Dis = 0,
}
impl From<Rxen> for bool {
    #[inline(always)]
    fn from(variant: Rxen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXEN` reader - Receive DMA enable. If this bit is set to 1, DMA for the receive FIFO is enabled."]
pub type RxenR = crate::BitReader<Rxen>;
impl RxenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxen {
        match self.bits {
            true => Rxen::En,
            false => Rxen::Dis,
        }
    }
    #[doc = "Enable RX DMA"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rxen::En
    }
    #[doc = "Disable RX DMA"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rxen::Dis
    }
}
#[doc = "Field `RXEN` writer - Receive DMA enable. If this bit is set to 1, DMA for the receive FIFO is enabled."]
pub type RxenW<'a, REG> = crate::BitWriter<'a, REG, Rxen>;
impl<'a, REG> RxenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable RX DMA"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rxen::En)
    }
    #[doc = "Disable RX DMA"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rxen::Dis)
    }
}
#[doc = "Transmit DMA enable. If this bit is set to 1, DMA for the transmit FIFO is enabled.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txen {
    #[doc = "1: Enable TX DMA"]
    En = 1,
    #[doc = "0: Disable TX DMA"]
    Dis = 0,
}
impl From<Txen> for bool {
    #[inline(always)]
    fn from(variant: Txen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXEN` reader - Transmit DMA enable. If this bit is set to 1, DMA for the transmit FIFO is enabled."]
pub type TxenR = crate::BitReader<Txen>;
impl TxenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txen {
        match self.bits {
            true => Txen::En,
            false => Txen::Dis,
        }
    }
    #[doc = "Enable TX DMA"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txen::En
    }
    #[doc = "Disable TX DMA"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txen::Dis
    }
}
#[doc = "Field `TXEN` writer - Transmit DMA enable. If this bit is set to 1, DMA for the transmit FIFO is enabled."]
pub type TxenW<'a, REG> = crate::BitWriter<'a, REG, Txen>;
impl<'a, REG> TxenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable TX DMA"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txen::En)
    }
    #[doc = "Disable TX DMA"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txen::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Receive DMA enable. If this bit is set to 1, DMA for the receive FIFO is enabled."]
    #[inline(always)]
    pub fn rxen(&self) -> RxenR {
        RxenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Transmit DMA enable. If this bit is set to 1, DMA for the transmit FIFO is enabled."]
    #[inline(always)]
    pub fn txen(&self) -> TxenR {
        TxenR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Receive DMA enable. If this bit is set to 1, DMA for the receive FIFO is enabled."]
    #[inline(always)]
    pub fn rxen(&mut self) -> RxenW<'_, DmacrSpec> {
        RxenW::new(self, 0)
    }
    #[doc = "Bit 8 - Transmit DMA enable. If this bit is set to 1, DMA for the transmit FIFO is enabled."]
    #[inline(always)]
    pub fn txen(&mut self) -> TxenW<'_, DmacrSpec> {
        TxenW::new(self, 8)
    }
}
#[doc = "uDMA Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`dmacr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmacr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmacrSpec;
impl crate::RegisterSpec for DmacrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmacr::R`](R) reader structure"]
impl crate::Readable for DmacrSpec {}
#[doc = "`write(|w| ..)` method takes [`dmacr::W`](W) writer structure"]
impl crate::Writable for DmacrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACR to value 0"]
impl crate::Resettable for DmacrSpec {}
