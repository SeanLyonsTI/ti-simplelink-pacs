#[doc = "Register `RETCFG2` reader"]
pub type R = crate::R<Retcfg2Spec>;
#[doc = "Register `RETCFG2` writer"]
pub type W = crate::W<Retcfg2Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader;
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, Retcfg2Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`retcfg2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`retcfg2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Retcfg2Spec;
impl crate::RegisterSpec for Retcfg2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`retcfg2::R`](R) reader structure"]
impl crate::Readable for Retcfg2Spec {}
#[doc = "`write(|w| ..)` method takes [`retcfg2::W`](W) writer structure"]
impl crate::Writable for Retcfg2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RETCFG2 to value 0x02"]
impl crate::Resettable for Retcfg2Spec {
    const RESET_VALUE: u32 = 0x02;
}
