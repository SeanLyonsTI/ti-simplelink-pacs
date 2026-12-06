#[doc = "Register `RETCFG1` reader"]
pub type R = crate::R<Retcfg1Spec>;
#[doc = "Register `RETCFG1` writer"]
pub type W = crate::W<Retcfg1Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::BitReader;
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, Retcfg1Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`retcfg1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`retcfg1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Retcfg1Spec;
impl crate::RegisterSpec for Retcfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`retcfg1::R`](R) reader structure"]
impl crate::Readable for Retcfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`retcfg1::W`](W) writer structure"]
impl crate::Writable for Retcfg1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RETCFG1 to value 0"]
impl crate::Resettable for Retcfg1Spec {}
