#[doc = "Register `TIME1U` reader"]
pub type R = crate::R<Time1uSpec>;
#[doc = "Field `VAL` reader - 31:0\\]
slice of RTC TIME\\[50:-2\\]. Slice has an LSB weight of 1 us and modular range 1h 11m 34.967296s. RTC.TIME is updated every LF clock modulo by a fixed or measured LFINC value and will thus on average update only every ~30.5 us. SYSTIM.TIME is synchronized to RTC TIME\\[31:-2\\]
and is updated every 250 ns if better resolution is needed (in addition to having a much shorter access time of 1-2 cycles instead of 22-26 cycles for RTC.TIMEx)."]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - 31:0\\]
slice of RTC TIME\\[50:-2\\]. Slice has an LSB weight of 1 us and modular range 1h 11m 34.967296s. RTC.TIME is updated every LF clock modulo by a fixed or measured LFINC value and will thus on average update only every ~30.5 us. SYSTIM.TIME is synchronized to RTC TIME\\[31:-2\\]
and is updated every 250 ns if better resolution is needed (in addition to having a much shorter access time of 1-2 cycles instead of 22-26 cycles for RTC.TIMEx)."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "RTC Time value register. 32-bit unsigned integer representing \\[31:0\\]
time slice of the real time clock counter. The counter runs on LFCLK. This field has a resolution of 1us, and range of about 1.19 hours.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`time1u::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Time1uSpec;
impl crate::RegisterSpec for Time1uSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`time1u::R`](R) reader structure"]
impl crate::Readable for Time1uSpec {}
#[doc = "`reset()` method sets TIME1U to value 0"]
impl crate::Resettable for Time1uSpec {
    const RESET_VALUE: u32 = 0;
}
