#[doc = "Register `MB1OUT` writer"]
pub type W = crate::W<Mb1outSpec>;
#[doc = "Field `MEM` writer - Output Mailbox Memory"]
pub type MemW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Output Mailbox Memory"]
    #[inline(always)]
    #[must_use]
    pub fn mem(&mut self) -> MemW<Mb1outSpec> {
        MemW::new(self, 0)
    }
}
#[doc = "Output Mailbox 1\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mb1out::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mb1outSpec;
impl crate::RegisterSpec for Mb1outSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`mb1out::W`](W) writer structure"]
impl crate::Writable for Mb1outSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MB1OUT to value 0"]
impl crate::Resettable for Mb1outSpec {
    const RESET_VALUE: u32 = 0;
}
