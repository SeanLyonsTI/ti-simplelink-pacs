#[doc = "Register `BUF3` reader"]
pub type R = crate::R<Buf3Spec>;
#[doc = "Register `BUF3` writer"]
pub type W = crate::W<Buf3Spec>;
#[doc = "Field `VAL` reader - Value of BUF\\[127:96\\]"]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Value of BUF\\[127:96\\]"]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Value of BUF\\[127:96\\]"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Value of BUF\\[127:96\\]"]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, Buf3Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "Buffer Word 3 BUF is a 128-bit auxiliary register that functions as a buffer, counter, or storage of operations in cipher modes. AUTOCFG.TRGAES decides if a write to this field triggers an AES operation.\n\nYou can [`read`](crate::Reg::read) this register and get [`buf3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`buf3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Buf3Spec;
impl crate::RegisterSpec for Buf3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`buf3::R`](R) reader structure"]
impl crate::Readable for Buf3Spec {}
#[doc = "`write(|w| ..)` method takes [`buf3::W`](W) writer structure"]
impl crate::Writable for Buf3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BUF3 to value 0"]
impl crate::Resettable for Buf3Spec {}
