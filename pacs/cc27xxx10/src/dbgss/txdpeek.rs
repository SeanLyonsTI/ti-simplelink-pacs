#[doc = "Register `TXDPEEK` reader"]
pub type R = crate::R<TxdpeekSpec>;
#[doc = "Field `VAL` reader - Transmit Data Peek Register. SACI command parameter word. TXCTL.TXDSTA not affected by read of TXDPEEK"]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Transmit Data Peek Register. SACI command parameter word. TXCTL.TXDSTA not affected by read of TXDPEEK"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "Transmit data peek register . This register is a read-only version of the TXD register that can be read by host and device without any side-effects. This register is used to peek at the values in TXD without affecting the FULL/EMPTY flag.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txdpeek::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxdpeekSpec;
impl crate::RegisterSpec for TxdpeekSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txdpeek::R`](R) reader structure"]
impl crate::Readable for TxdpeekSpec {}
#[doc = "`reset()` method sets TXDPEEK to value 0"]
impl crate::Resettable for TxdpeekSpec {
    const RESET_VALUE: u32 = 0;
}
