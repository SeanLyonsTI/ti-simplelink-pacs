#[doc = "Register `RXDMA_TTO_NDAT1` reader"]
pub type R = crate::R<RxdmaTtoNdat1Spec>;
#[doc = "NDAT1 value to be programmed onto MCAN.NDAT1 MMR. Automatically updated by HW.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Ndat1Val {
    #[doc = "2147483648: max value = (bit 31 set) = 0x80000000"]
    Max = 2147483648,
    #[doc = "0: Min value = 0x0 (not bits set)"]
    Min = 0,
}
impl From<Ndat1Val> for u32 {
    #[inline(always)]
    fn from(variant: Ndat1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ndat1Val {
    type Ux = u32;
}
impl crate::IsEnum for Ndat1Val {}
#[doc = "Field `NDAT1_VAL` reader - NDAT1 value to be programmed onto MCAN.NDAT1 MMR. Automatically updated by HW."]
pub type Ndat1ValR = crate::FieldReader<Ndat1Val>;
impl Ndat1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ndat1Val> {
        match self.bits {
            2147483648 => Some(Ndat1Val::Max),
            0 => Some(Ndat1Val::Min),
            _ => None,
        }
    }
    #[doc = "max value = (bit 31 set) = 0x80000000"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Ndat1Val::Max
    }
    #[doc = "Min value = 0x0 (not bits set)"]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Ndat1Val::Min
    }
}
impl R {
    #[doc = "Bits 0:31 - NDAT1 value to be programmed onto MCAN.NDAT1 MMR. Automatically updated by HW."]
    #[inline(always)]
    pub fn ndat1_val(&self) -> Ndat1ValR {
        Ndat1ValR::new(self.bits)
    }
}
#[doc = "Rx Buffer two-to-one DMA mode, hardware NDAT1 value register. The address of this register is programmed as the DMA source address register for moving NDAT1 value during DMA operation. This register is automatically updated on the fly depending on FE001/FE010 (Rxbuf(x)/Rxbuf(x+1)) ongoing transfer.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxdma_tto_ndat1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxdmaTtoNdat1Spec;
impl crate::RegisterSpec for RxdmaTtoNdat1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxdma_tto_ndat1::R`](R) reader structure"]
impl crate::Readable for RxdmaTtoNdat1Spec {}
#[doc = "`reset()` method sets RXDMA_TTO_NDAT1 to value 0"]
impl crate::Resettable for RxdmaTtoNdat1Spec {
    const RESET_VALUE: u32 = 0;
}
