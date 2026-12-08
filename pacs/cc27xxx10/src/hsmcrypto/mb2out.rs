#[doc = "Register `MB2OUT` writer"]
pub type W = crate::W<Mb2outSpec>;
#[doc = "Field `MEM` writer - Output Mailbox Memory"]
pub type MemW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Output Mailbox Memory"]
    #[inline(always)]
    pub fn mem(&mut self) -> MemW<'_, Mb2outSpec> {
        MemW::new(self, 0)
    }
}
#[doc = "Output Mailbox 2\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mb2out::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mb2outSpec;
impl crate::RegisterSpec for Mb2outSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`mb2out::W`](W) writer structure"]
impl crate::Writable for Mb2outSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MB2OUT to value 0"]
impl crate::Resettable for Mb2outSpec {}
