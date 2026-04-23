#[doc = "Register `TIME8U` reader"]
pub type R = crate::R<Time8uSpec>;
#[doc = "Field `VAL` reader - 34:3\\]
slice of RTC TIME\\[50:-2\\]. Slice has an LSB weight of 8 us and modular range 9h 32m 39.73836s. RTC.TIME is updated every LF clock modulo by a fixed or measured LFINC value and will thus on average update only every ~30.5 us. SYSTIM.TIME is synchronized to RTC TIME\\[31:-2\\]
and is updated every 250 ns if better resolution is needed (in addition to having a much shorter access time of 1-2 cycles instead of 22-26 cycles for RTC.TIMEx)."]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - 34:3\\]
slice of RTC TIME\\[50:-2\\]. Slice has an LSB weight of 8 us and modular range 9h 32m 39.73836s. RTC.TIME is updated every LF clock modulo by a fixed or measured LFINC value and will thus on average update only every ~30.5 us. SYSTIM.TIME is synchronized to RTC TIME\\[31:-2\\]
and is updated every 250 ns if better resolution is needed (in addition to having a much shorter access time of 1-2 cycles instead of 22-26 cycles for RTC.TIMEx)."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "RTC Time value register. 32-bit unsigned integer representing \\[34:3\\]
time slice of the real time clock counter. The counter runs on LFCLK. This field has a resolution of 8us, and range of about 9.5 hours.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`time8u::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Time8uSpec;
impl crate::RegisterSpec for Time8uSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`time8u::R`](R) reader structure"]
impl crate::Readable for Time8uSpec {}
#[doc = "`reset()` method sets TIME8U to value 0"]
impl crate::Resettable for Time8uSpec {
    const RESET_VALUE: u32 = 0;
}
