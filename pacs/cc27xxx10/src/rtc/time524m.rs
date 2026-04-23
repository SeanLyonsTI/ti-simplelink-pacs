#[doc = "Register `TIME524M` reader"]
pub type R = crate::R<Time524mSpec>;
#[doc = "Field `VAL` reader - 50:19\\]
slice of RTC TIME\\[50:-2\\]. Slice has an LSB weight of 0.524288s and modular range of approximately 71 years 147 days 11h 56m 53s. RTC.TIME is updated every LF clock modulo by a fixed or measured LFINC value and will thus on average update only every ~30.5 us. SYSTIM.TIME is synchronized to RTC TIME\\[31:-2\\]
and is updated every 250 ns if better resolution is needed (in addition to having a much shorter access time of 1-2 cycles instead of 22-26 cycles for RTC.TIMEx)."]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - 50:19\\]
slice of RTC TIME\\[50:-2\\]. Slice has an LSB weight of 0.524288s and modular range of approximately 71 years 147 days 11h 56m 53s. RTC.TIME is updated every LF clock modulo by a fixed or measured LFINC value and will thus on average update only every ~30.5 us. SYSTIM.TIME is synchronized to RTC TIME\\[31:-2\\]
and is updated every 250 ns if better resolution is needed (in addition to having a much shorter access time of 1-2 cycles instead of 22-26 cycles for RTC.TIMEx)."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "RTC time value register. 32-bit unsigned integer representing \\[50:19\\]
time slice of the real time clock counter. This field has a resolution of about 0.5s and a range of about 71.4 years.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`time524m::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Time524mSpec;
impl crate::RegisterSpec for Time524mSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`time524m::R`](R) reader structure"]
impl crate::Readable for Time524mSpec {}
#[doc = "`reset()` method sets TIME524M to value 0"]
impl crate::Resettable for Time524mSpec {
    const RESET_VALUE: u32 = 0;
}
