#[doc = "Register `TEST3` reader"]
pub type R = crate::R<Test3Spec>;
#[doc = "Register `TEST3` writer"]
pub type W = crate::W<Test3Spec>;
#[doc = "Field `CAL_ACUML` reader - Internal. Only to be used through TI provided API."]
pub type CalAcumlR = crate::FieldReader<u32>;
#[doc = "Field `CAL_ACUML` writer - Internal. Only to be used through TI provided API."]
pub type CalAcumlW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal_acuml(&self) -> CalAcumlR {
        CalAcumlR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal_acuml(&mut self) -> CalAcumlW<'_, Test3Spec> {
        CalAcumlW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`test3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`test3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Test3Spec;
impl crate::RegisterSpec for Test3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`test3::R`](R) reader structure"]
impl crate::Readable for Test3Spec {}
#[doc = "`write(|w| ..)` method takes [`test3::W`](W) writer structure"]
impl crate::Writable for Test3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TEST3 to value 0"]
impl crate::Resettable for Test3Spec {}
