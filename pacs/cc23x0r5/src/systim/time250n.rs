#[doc = "Register `TIME250N` reader"]
pub type R = crate::R<Time250nSpec>;
#[doc = "Field `VAL` reader - 32-bit counter value \\[31:0\\]. This will provide a 250ns resolution and a range of 17.9m."]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - 32-bit counter value \\[31:0\\]. This will provide a 250ns resolution and a range of 17.9m."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "Systimer Counter Value - 250ns resolution. This 32-bit value reads out bits \\[31:0\\]
of the systimer counter. The counter is 34-bit and runs on CLKSVT/12. It maintains a resolution of 250ns with a range of about 17.9m.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`time250n::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
