#[doc = "Register `KEY0` reader"]
pub type R = crate::R<Key0Spec>;
#[doc = "Register `KEY0` writer"]
pub type W = crate::W<Key0Spec>;
#[doc = "Field `VAL` reader - Value of KEY\\[31:0\\]"]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Value of KEY\\[31:0\\]"]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Value of KEY\\[31:0\\]"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Value of KEY\\[31:0\\]"]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, Key0Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "Key Word 0 Write KEY0 through KEY3 to populate the 128-bit key. The key is not consumed by the hardware. It is hence not required to reload the key for subsequent block encryptions/decryptions unless required by the application.\n\nYou can [`read`](crate::Reg::read) this register and get [`key0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key0Spec;
impl crate::RegisterSpec for Key0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key0::R`](R) reader structure"]
impl crate::Readable for Key0Spec {}
#[doc = "`write(|w| ..)` method takes [`key0::W`](W) writer structure"]
impl crate::Writable for Key0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets KEY0 to value 0"]
impl crate::Resettable for Key0Spec {}
