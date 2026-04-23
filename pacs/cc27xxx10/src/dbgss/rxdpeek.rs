#[doc = "Register `RXDPEEK` reader"]
pub type R = crate::R<RxdpeekSpec>;
#[doc = "Field `VAL` reader - Receive Data Peek Register. SACI command response word. RXCTL.RXDSTA not affected by read of RXDPEEK"]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Receive Data Peek Register. SACI command response word. RXCTL.RXDSTA not affected by read of RXDPEEK"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "Receive data peek register. The RXDPEEK register is a read-only version of the RXD register that can be read by host and device without any side-effects This register is used to peek at the values in Receive Data Register without affecting the FULL/EMPTY flag.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxdpeek::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxdpeekSpec;
impl crate::RegisterSpec for RxdpeekSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxdpeek::R`](R) reader structure"]
impl crate::Readable for RxdpeekSpec {}
#[doc = "`reset()` method sets RXDPEEK to value 0"]
impl crate::Resettable for RxdpeekSpec {
    const RESET_VALUE: u32 = 0;
}
