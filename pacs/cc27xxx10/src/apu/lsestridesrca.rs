#[doc = "Register `LSESTRIDESRCA` reader"]
pub type R = crate::R<LsestridesrcaSpec>;
#[doc = "Register `LSESTRIDESRCA` writer"]
pub type W = crate::W<LsestridesrcaSpec>;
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
    pub fn val(&mut self) -> ValW<'_, LsestridesrcaSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`lsestridesrca::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lsestridesrca::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LsestridesrcaSpec;
impl crate::RegisterSpec for LsestridesrcaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lsestridesrca::R`](R) reader structure"]
impl crate::Readable for LsestridesrcaSpec {}
#[doc = "`write(|w| ..)` method takes [`lsestridesrca::W`](W) writer structure"]
impl crate::Writable for LsestridesrcaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LSESTRIDESRCA to value 0"]
impl crate::Resettable for LsestridesrcaSpec {}
