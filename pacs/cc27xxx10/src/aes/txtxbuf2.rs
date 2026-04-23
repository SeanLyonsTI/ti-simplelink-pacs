#[doc = "Register `TXTXBUF2` reader"]
pub type R = crate::R<Txtxbuf2Spec>;
#[doc = "Field `VAL` reader - Value read will be TXT2.VAL XOR BUF2.VAL"]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Value read will be TXT2.VAL XOR BUF2.VAL"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "Text Word 2 XOR Buffer Word 2 Read this register to obtain plaintext during CFB decryption.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txtxbuf2::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Txtxbuf2Spec;
impl crate::RegisterSpec for Txtxbuf2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txtxbuf2::R`](R) reader structure"]
impl crate::Readable for Txtxbuf2Spec {}
#[doc = "`reset()` method sets TXTXBUF2 to value 0"]
impl crate::Resettable for Txtxbuf2Spec {
    const RESET_VALUE: u32 = 0;
}
