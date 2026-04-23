#[doc = "Register `CH1CC8U` reader"]
pub type R = crate::R<Ch1cc8uSpec>;
#[doc = "Field `VAL` reader - TIME8U.VAL captured value at the last selected edge of capture event."]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:20 - TIME8U.VAL captured value at the last selected edge of capture event."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits & 0x001f_ffff)
    }
}
#[doc = "Channel 1 capture value. This register captures the RTC time slice \\[34:3\\]
on each selected edge of the capture event when the ARMSET.CH1 = 1.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch1cc8u::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch1cc8uSpec;
impl crate::RegisterSpec for Ch1cc8uSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch1cc8u::R`](R) reader structure"]
impl crate::Readable for Ch1cc8uSpec {}
#[doc = "`reset()` method sets CH1CC8U to value 0"]
impl crate::Resettable for Ch1cc8uSpec {
    const RESET_VALUE: u32 = 0;
}
