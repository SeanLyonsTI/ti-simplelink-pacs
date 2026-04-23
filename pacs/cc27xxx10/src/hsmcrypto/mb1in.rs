#[doc = "Register `MB1IN` reader"]
pub type R = crate::R<Mb1inSpec>;
#[doc = "Field `MEM` reader - Input Mailbox Memory"]
pub type MemR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Input Mailbox Memory"]
    #[inline(always)]
    pub fn mem(&self) -> MemR {
        MemR::new(self.bits)
    }
}
#[doc = "Input Mailbox 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mb1in::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mb1inSpec;
impl crate::RegisterSpec for Mb1inSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mb1in::R`](R) reader structure"]
impl crate::Readable for Mb1inSpec {}
#[doc = "`reset()` method sets MB1IN to value 0"]
impl crate::Resettable for Mb1inSpec {
    const RESET_VALUE: u32 = 0;
}
