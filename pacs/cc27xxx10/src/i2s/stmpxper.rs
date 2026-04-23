#[doc = "Register `STMPXPER` reader"]
pub type R = crate::R<StmpxperSpec>;
#[doc = "Field `VALUE` reader - The number of 24 MHz clock cycles in the previous WCLK period (that is - the next value of the XOSC counter at the positive WCLK edge, had it not been reset to 0). The value is cleared when STMPCTL.STMPEN = 0."]
pub type ValueR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - The number of 24 MHz clock cycles in the previous WCLK period (that is - the next value of the XOSC counter at the positive WCLK edge, had it not been reset to 0). The value is cleared when STMPCTL.STMPEN = 0."]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "The register gives the XOSC period value\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpxper::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StmpxperSpec;
impl crate::RegisterSpec for StmpxperSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stmpxper::R`](R) reader structure"]
impl crate::Readable for StmpxperSpec {}
#[doc = "`reset()` method sets STMPXPER to value 0"]
impl crate::Resettable for StmpxperSpec {
    const RESET_VALUE: u32 = 0;
}
