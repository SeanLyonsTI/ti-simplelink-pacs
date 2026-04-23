#[doc = "Register `TIME1U` reader"]
pub type R = crate::R<Time1uSpec>;
#[doc = "Field `VAL` reader - 32-bit counter value \\[33:2\\]. This will provide a resolution of 1us and a range of 1hr and 11m."]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - 32-bit counter value \\[33:2\\]. This will provide a resolution of 1us and a range of 1hr and 11m."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "Systimer Counter Value - 1μs resolution This 32-bit value reads out bits\\[33:2\\]
of the systimer counter. The counter is 34-bit and runs on CLKSVT/12. It maintains a resolution of 1us with a range of about 1 h 11m.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`time1u::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
