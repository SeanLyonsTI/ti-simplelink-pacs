#[doc = "Register `TXTXBUF3` reader"]
pub type R = crate::R<Txtxbuf3Spec>;
#[doc = "Field `VAL` reader - Value read will be TXT3.VAL XOR BUF3.VAL"]
pub type ValR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Value read will be TXT3.VAL XOR BUF3.VAL"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
#[doc = "Text Word 3 XOR Buffer Word3 Read this register to obtain plaintext during CFB decryption.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txtxbuf3::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Txtxbuf3Spec;
impl crate::RegisterSpec for Txtxbuf3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txtxbuf3::R`](R) reader structure"]
impl crate::Readable for Txtxbuf3Spec {}
#[doc = "`reset()` method sets TXTXBUF3 to value 0"]
impl crate::Resettable for Txtxbuf3Spec {
    const RESET_VALUE: u32 = 0;
}
