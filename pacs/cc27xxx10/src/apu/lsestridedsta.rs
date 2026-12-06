#[doc = "Register `LSESTRIDEDSTA` reader"]
pub type R = crate::R<LsestridedstaSpec>;
#[doc = "Register `LSESTRIDEDSTA` writer"]
pub type W = crate::W<LsestridedstaSpec>;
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
    pub fn val(&mut self) -> ValW<'_, LsestridedstaSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`lsestridedsta::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lsestridedsta::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LsestridedstaSpec;
impl crate::RegisterSpec for LsestridedstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lsestridedsta::R`](R) reader structure"]
impl crate::Readable for LsestridedstaSpec {}
#[doc = "`write(|w| ..)` method takes [`lsestridedsta::W`](W) writer structure"]
impl crate::Writable for LsestridedstaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LSESTRIDEDSTA to value 0"]
impl crate::Resettable for LsestridedstaSpec {}
