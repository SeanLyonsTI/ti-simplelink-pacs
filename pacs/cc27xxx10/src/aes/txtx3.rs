#[doc = "Register `TXTX3` writer"]
pub type W = crate::W<Txtx3Spec>;
#[doc = "Field `VAL` writer - Value in TXT3 will be TXT3.VAL = VAL XOR TXT3.VAL"]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Value in TXT3 will be TXT3.VAL = VAL XOR TXT3.VAL"]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, Txtx3Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "Text Word 3 XOR Write data to this register to XOR data with contents in TXT3.VAL. AUTOCFG.TRGAES decides if a write to or a read of this field triggers an AES operation.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`txtx3::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Txtx3Spec;
impl crate::RegisterSpec for Txtx3Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`txtx3::W`](W) writer structure"]
impl crate::Writable for Txtx3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TXTX3 to value 0"]
impl crate::Resettable for Txtx3Spec {}
