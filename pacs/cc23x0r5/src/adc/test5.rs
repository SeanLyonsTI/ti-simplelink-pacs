#[doc = "Register `TEST5` reader"]
pub type R = crate::R<Test5Spec>;
#[doc = "Register `TEST5` writer"]
pub type W = crate::W<Test5Spec>;
#[doc = "Field `CAL_CAP_CTL` reader - Internal. Only to be used through TI provided API."]
pub type CalCapCtlR = crate::FieldReader<u16>;
#[doc = "Field `CAL_CAP_CTL` writer - Internal. Only to be used through TI provided API."]
pub type CalCapCtlW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal_cap_ctl(&self) -> CalCapCtlR {
        CalCapCtlR::new((self.bits & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal_cap_ctl(&mut self) -> CalCapCtlW<'_, Test5Spec> {
        CalCapCtlW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`test5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`test5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Test5Spec;
impl crate::RegisterSpec for Test5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`test5::R`](R) reader structure"]
impl crate::Readable for Test5Spec {}
#[doc = "`write(|w| ..)` method takes [`test5::W`](W) writer structure"]
impl crate::Writable for Test5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TEST5 to value 0"]
impl crate::Resettable for Test5Spec {}
