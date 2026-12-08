#[doc = "Register `TDCTRIGCNT` reader"]
pub type R = crate::R<TdctrigcntSpec>;
#[doc = "Register `TDCTRIGCNT` writer"]
pub type W = crate::W<TdctrigcntSpec>;
#[doc = "Field `CNT` reader - Internal. Only to be used through TI provided API."]
pub type CntR = crate::FieldReader<u16>;
#[doc = "Field `CNT` writer - Internal. Only to be used through TI provided API."]
pub type CntW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cnt(&self) -> CntR {
        CntR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cnt(&mut self) -> CntW<'_, TdctrigcntSpec> {
        CntW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`tdctrigcnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tdctrigcnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdctrigcntSpec;
impl crate::RegisterSpec for TdctrigcntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdctrigcnt::R`](R) reader structure"]
impl crate::Readable for TdctrigcntSpec {}
#[doc = "`write(|w| ..)` method takes [`tdctrigcnt::W`](W) writer structure"]
impl crate::Writable for TdctrigcntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TDCTRIGCNT to value 0"]
impl crate::Resettable for TdctrigcntSpec {}
