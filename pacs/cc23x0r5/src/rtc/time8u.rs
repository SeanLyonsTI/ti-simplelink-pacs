#[doc = "Register `TIME8U` reader"]
pub type R = crate::R<Time8uSpec>;
#[doc = "Field `VAL` reader - Unsigned integer representing \\[34:3\\]slice of real time counter."]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Unsigned integer representing \\[34:3\\]slice of real time counter."]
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
