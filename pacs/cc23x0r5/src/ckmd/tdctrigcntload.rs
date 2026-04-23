#[doc = "Register `TDCTRIGCNTLOAD` reader"]
pub type R = crate::R<TdctrigcntloadSpec>;
#[doc = "Register `TDCTRIGCNTLOAD` writer"]
pub type W = crate::W<TdctrigcntloadSpec>;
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
    #[must_use]
    pub fn cnt(&mut self) -> CntW<TdctrigcntloadSpec> {
        CntW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdctrigcntload::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdctrigcntload::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdctrigcntloadSpec;
impl crate::RegisterSpec for TdctrigcntloadSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdctrigcntload::R`](R) reader structure"]
impl crate::Readable for TdctrigcntloadSpec {}
#[doc = "`write(|w| ..)` method takes [`tdctrigcntload::W`](W) writer structure"]
impl crate::Writable for TdctrigcntloadSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TDCTRIGCNTLOAD to value 0"]
impl crate::Resettable for TdctrigcntloadSpec {
    const RESET_VALUE: u32 = 0;
}
