#[doc = "Register `TIME250N` reader"]
pub type R = crate::R<Time250nSpec>;
#[doc = "Field `VAL` reader - 29:-2\\]
slice of RTC TIME\\[50:-2\\]. Slice has an LSB weight of 250 ns and modular range 17m 53.74182002 s. RTC.TIME is updated every LF clock modulo by a fixed or measured LFINC value and will thus on average update only every ~30.5 us. SYSTIM.TIME is synchronized to RTC TIME\\[31:-2\\]
and is updated every 250 ns if better resolution is needed (in addition to having a much shorter access time of 1-2 cycles instead of 22-26 cycles for RTC.TIMEx)."]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - 29:-2\\]
slice of RTC TIME\\[50:-2\\]. Slice has an LSB weight of 250 ns and modular range 17m 53.74182002 s. RTC.TIME is updated every LF clock modulo by a fixed or measured LFINC value and will thus on average update only every ~30.5 us. SYSTIM.TIME is synchronized to RTC TIME\\[31:-2\\]
and is updated every 250 ns if better resolution is needed (in addition to having a much shorter access time of 1-2 cycles instead of 22-26 cycles for RTC.TIMEx)."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "RTC Time value register. 32-bit unsigned integer representing \\[29:-2\\]
time slice of the real time clock counter. The counter runs on LFCLK. This field has a resolution of 250ns, and range of about 17.8 minutes.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`time250n::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Time250nSpec;
impl crate::RegisterSpec for Time250nSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`time250n::R`](R) reader structure"]
impl crate::Readable for Time250nSpec {}
#[doc = "`reset()` method sets TIME250N to value 0"]
impl crate::Resettable for Time250nSpec {
    const RESET_VALUE: u32 = 0;
}
