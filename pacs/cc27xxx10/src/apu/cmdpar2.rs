#[doc = "Register `CMDPAR2` reader"]
pub type R = crate::R<Cmdpar2Spec>;
#[doc = "Register `CMDPAR2` writer"]
pub type W = crate::W<Cmdpar2Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<u16>;
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 11, u16>;
impl R {
    #[doc = "Bits 0:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, Cmdpar2Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`cmdpar2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmdpar2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cmdpar2Spec;
impl crate::RegisterSpec for Cmdpar2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cmdpar2::R`](R) reader structure"]
impl crate::Readable for Cmdpar2Spec {}
#[doc = "`write(|w| ..)` method takes [`cmdpar2::W`](W) writer structure"]
impl crate::Writable for Cmdpar2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMDPAR2 to value 0"]
impl crate::Resettable for Cmdpar2Spec {}
