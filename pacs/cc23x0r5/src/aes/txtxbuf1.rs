#[doc = "Register `TXTXBUF1` reader"]
pub type R = crate::R<Txtxbuf1Spec>;
#[doc = "Field `VAL` reader - Value read will be TXT1.VAL XOR BUF1.VAL"]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Value read will be TXT1.VAL XOR BUF1.VAL"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "Text Word 1 XOR Buffer Word 1 Read this register to obtain plaintext during CFB decryption.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txtxbuf1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Txtxbuf1Spec;
impl crate::RegisterSpec for Txtxbuf1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txtxbuf1::R`](R) reader structure"]
impl crate::Readable for Txtxbuf1Spec {}
#[doc = "`reset()` method sets TXTXBUF1 to value 0"]
impl crate::Resettable for Txtxbuf1Spec {
    const RESET_VALUE: u32 = 0;
}
