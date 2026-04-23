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
    #[must_use]
    pub fn val(&mut self) -> ValW<LsestridesrcbSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsestridesrcb::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsestridesrcb::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LsestridesrcbSpec;
impl crate::RegisterSpec for LsestridesrcbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lsestridesrcb::R`](R) reader structure"]
impl crate::Readable for LsestridesrcbSpec {}
#[doc = "`write(|w| ..)` method takes [`lsestridesrcb::W`](W) writer structure"]
impl crate::Writable for LsestridesrcbSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LSESTRIDESRCB to value 0"]
impl crate::Resettable for LsestridesrcbSpec {
    const RESET_VALUE: u32 = 0;
}
