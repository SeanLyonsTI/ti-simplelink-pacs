#[doc = "Register `TXTX2` writer"]
pub type W = crate::W<Txtx2Spec>;
#[doc = "Field `VAL` writer - Value in TXT2 will be TXT2.VAL = VAL XOR TXT2.VAL"]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Value in TXT2 will be TXT2.VAL = VAL XOR TXT2.VAL"]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, Txtx2Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "Text Word 2 XOR Write data to this register to XOR data with contents in TXT2.VAL.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`txtx2::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Txtx2Spec;
impl crate::RegisterSpec for Txtx2Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`txtx2::W`](W) writer structure"]
impl crate::Writable for Txtx2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TXTX2 to value 0"]
impl crate::Resettable for Txtx2Spec {}
