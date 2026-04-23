#[doc = "Register `TXTXBUF0` reader"]
pub type R = crate::R<Txtxbuf0Spec>;
#[doc = "Field `VAL` reader - Value read will be TXT0.VAL XOR BUF0.VAL"]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Value read will be TXT0.VAL XOR BUF0.VAL"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "Text Word 0 XOR Buffer Word 0 Read this register to obtain plaintext during CFB decryption.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txtxbuf0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Txtxbuf0Spec;
impl crate::RegisterSpec for Txtxbuf0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txtxbuf0::R`](R) reader structure"]
impl crate::Readable for Txtxbuf0Spec {}
#[doc = "`reset()` method sets TXTXBUF0 to value 0"]
impl crate::Resettable for Txtxbuf0Spec {
    const RESET_VALUE: u32 = 0;
}
