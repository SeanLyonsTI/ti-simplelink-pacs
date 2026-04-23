#[doc = "Register `CH0CC250N` reader"]
pub type R = crate::R<Ch0cc250nSpec>;
#[doc = "Register `CH0CC250N` writer"]
pub type W = crate::W<Ch0cc250nSpec>;
#[doc = "Field `VAL` reader - RTC Channel 0 compare value. This value is compared against TIME8U.VAL. A Channel 0 event is generated when TIME8U.VAL value reaches or exceeds this compare value."]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - RTC Channel 0 compare value. This value is compared against TIME8U.VAL. A Channel 0 event is generated when TIME8U.VAL value reaches or exceeds this compare value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - RTC Channel 0 compare value. This value is compared against TIME8U.VAL. A Channel 0 event is generated when TIME8U.VAL value reaches or exceeds this compare value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - RTC Channel 0 compare value. This value is compared against TIME8U.VAL. A Channel 0 event is generated when TIME8U.VAL value reaches or exceeds this compare value."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<Ch0cc250nSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Channel 0 compare value with 250ns resolution. A read to this register returns the value {CH0CC8U\\[29:3\\], 5b’0} A write to this register arms the channel in compare mode. Event would occur at the same time +/ Tlfclk/2 on the RTC as if it was written to SYSTIM.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch0cc250n::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch0cc250n::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch0cc250nSpec;
impl crate::RegisterSpec for Ch0cc250nSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch0cc250n::R`](R) reader structure"]
impl crate::Readable for Ch0cc250nSpec {}
#[doc = "`write(|w| ..)` method takes [`ch0cc250n::W`](W) writer structure"]
impl crate::Writable for Ch0cc250nSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CH0CC250N to value 0"]
impl crate::Resettable for Ch0cc250nSpec {
    const RESET_VALUE: u32 = 0;
}
