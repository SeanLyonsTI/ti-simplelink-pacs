#[doc = "Register `TIMPER` reader"]
pub type R = crate::R<TimperSpec>;
#[doc = "Register `TIMPER` writer"]
pub type W = crate::W<TimperSpec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<u16>;
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, TimperSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`timper::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timper::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimperSpec;
impl crate::RegisterSpec for TimperSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timper::R`](R) reader structure"]
impl crate::Readable for TimperSpec {}
#[doc = "`write(|w| ..)` method takes [`timper::W`](W) writer structure"]
impl crate::Writable for TimperSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TIMPER to value 0"]
impl crate::Resettable for TimperSpec {}
