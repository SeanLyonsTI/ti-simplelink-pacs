#[doc = "Register `LSESTRIDESRCB` reader"]
pub type R = crate::R<LsestridesrcbSpec>;
#[doc = "Register `LSESTRIDESRCB` writer"]
pub type W = crate::W<LsestridesrcbSpec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader;
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, LsestridesrcbSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`lsestridesrcb::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lsestridesrcb::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LsestridesrcbSpec;
impl crate::RegisterSpec for LsestridesrcbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lsestridesrcb::R`](R) reader structure"]
impl crate::Readable for LsestridesrcbSpec {}
#[doc = "`write(|w| ..)` method takes [`lsestridesrcb::W`](W) writer structure"]
impl crate::Writable for LsestridesrcbSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LSESTRIDESRCB to value 0"]
impl crate::Resettable for LsestridesrcbSpec {}
