#[doc = "Register `PARERR` reader"]
pub type R = crate::R<ParerrSpec>;
#[doc = "Field `ADDR` reader - Parity Error Address Offset.##br##This holds the address offset that first generated the parity error and an interrupt is generated. ##br##This register is 'Clear-On-Read'"]
pub type AddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Parity Error Address Offset.##br##This holds the address offset that first generated the parity error and an interrupt is generated. ##br##This register is 'Clear-On-Read'"]
    #[inline(always)]
    pub fn addr(&self) -> AddrR {
        AddrR::new(self.bits)
    }
}
#[doc = "Parity error\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`parerr::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ParerrSpec;
impl crate::RegisterSpec for ParerrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`parerr::R`](R) reader structure"]
impl crate::Readable for ParerrSpec {}
#[doc = "`reset()` method sets PARERR to value 0"]
impl crate::Resettable for ParerrSpec {
    const RESET_VALUE: u32 = 0;
}
