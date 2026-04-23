#[doc = "Register `MB2IN` reader"]
pub type R = crate::R<Mb2inSpec>;
#[doc = "Field `MEM` reader - Input Mailbox Memory"]
pub type MemR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Input Mailbox Memory"]
    #[inline(always)]
    pub fn mem(&self) -> MemR {
        MemR::new(self.bits)
    }
}
#[doc = "Input Mailbox 2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mb2in::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mb2inSpec;
impl crate::RegisterSpec for Mb2inSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mb2in::R`](R) reader structure"]
impl crate::Readable for Mb2inSpec {}
#[doc = "`reset()` method sets MB2IN to value 0"]
impl crate::Resettable for Mb2inSpec {
    const RESET_VALUE: u32 = 0;
}
