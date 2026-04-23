#[doc = "Register `RXDMA_TTO_FE0_BA` reader"]
pub type R = crate::R<RxdmaTtoFe0BaSpec>;
#[doc = "Register `RXDMA_TTO_FE0_BA` writer"]
pub type W = crate::W<RxdmaTtoFe0BaSpec>;
#[doc = "FE0 Rx Buf x Base adddress (14:2). Address should be compited based on the 14-bit RBSA (Rx buffer start address) + offset (depending on Rx buffer element index value and data length code (DLC) for all the buffer elements before the Rx buffer element (x))\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum BaseAddr {
    #[doc = "8191: Max address offset within MCANSS SRAM: 0x1fff"]
    Max = 8191,
    #[doc = "0: Min address offset within MCANSS SRAM: 0x0"]
    Min = 0,
}
impl From<BaseAddr> for u16 {
    #[inline(always)]
    fn from(variant: BaseAddr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BaseAddr {
    type Ux = u16;
}
impl crate::IsEnum for BaseAddr {}
#[doc = "Field `BASE_ADDR` reader - FE0 Rx Buf x Base adddress (14:2). Address should be compited based on the 14-bit RBSA (Rx buffer start address) + offset (depending on Rx buffer element index value and data length code (DLC) for all the buffer elements before the Rx buffer element (x))"]
pub type BaseAddrR = crate::FieldReader<BaseAddr>;
impl BaseAddrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<BaseAddr> {
        match self.bits {
            8191 => Some(BaseAddr::Max),
            0 => Some(BaseAddr::Min),
            _ => None,
        }
    }
    #[doc = "Max address offset within MCANSS SRAM: 0x1fff"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == BaseAddr::Max
    }
    #[doc = "Min address offset within MCANSS SRAM: 0x0"]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == BaseAddr::Min
    }
}
#[doc = "Field `BASE_ADDR` writer - FE0 Rx Buf x Base adddress (14:2). Address should be compited based on the 14-bit RBSA (Rx buffer start address) + offset (depending on Rx buffer element index value and data length code (DLC) for all the buffer elements before the Rx buffer element (x))"]
pub type BaseAddrW<'a, REG> = crate::FieldWriter<'a, REG, 13, BaseAddr>;
impl<'a, REG> BaseAddrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Max address offset within MCANSS SRAM: 0x1fff"]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(BaseAddr::Max)
    }
    #[doc = "Min address offset within MCANSS SRAM: 0x0"]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(BaseAddr::Min)
    }
}
impl R {
    #[doc = "Bits 2:14 - FE0 Rx Buf x Base adddress (14:2). Address should be compited based on the 14-bit RBSA (Rx buffer start address) + offset (depending on Rx buffer element index value and data length code (DLC) for all the buffer elements before the Rx buffer element (x))"]
    #[inline(always)]
    pub fn base_addr(&self) -> BaseAddrR {
        BaseAddrR::new(((self.bits >> 2) & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 2:14 - FE0 Rx Buf x Base adddress (14:2). Address should be compited based on the 14-bit RBSA (Rx buffer start address) + offset (depending on Rx buffer element index value and data length code (DLC) for all the buffer elements before the Rx buffer element (x))"]
    #[inline(always)]
    #[must_use]
    pub fn base_addr(&mut self) -> BaseAddrW<RxdmaTtoFe0BaSpec> {
        BaseAddrW::new(self, 2)
    }
}
#[doc = "Rx buffer (index x) base address. $lt;Internal: Absolute address within MCAN IP: 0x7938$gt; Applicable to Rx buffer DMA two-to-one mode mapped to FE001 trigger: $gt;$gt; LS bits 0:1 in this MMR are reserved and read as '0' as the MCAN SRAM is 4 byte data addressable. $gt;$gt; Index x is selected using MCANSS_DMAn_CTL.RX_FE_TTO_SEL bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxdma_tto_fe0_ba::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxdma_tto_fe0_ba::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxdmaTtoFe0BaSpec;
impl crate::RegisterSpec for RxdmaTtoFe0BaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxdma_tto_fe0_ba::R`](R) reader structure"]
impl crate::Readable for RxdmaTtoFe0BaSpec {}
#[doc = "`write(|w| ..)` method takes [`rxdma_tto_fe0_ba::W`](W) writer structure"]
impl crate::Writable for RxdmaTtoFe0BaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RXDMA_TTO_FE0_BA to value 0"]
impl crate::Resettable for RxdmaTtoFe0BaSpec {
    const RESET_VALUE: u32 = 0;
}
