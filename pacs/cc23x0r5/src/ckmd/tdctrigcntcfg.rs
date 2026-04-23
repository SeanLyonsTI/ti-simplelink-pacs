#[doc = "Register `TDCTRIGCNTCFG` reader"]
pub type R = crate::R<TdctrigcntcfgSpec>;
#[doc = "Register `TDCTRIGCNTCFG` writer"]
pub type W = crate::W<TdctrigcntcfgSpec>;
#[doc = "Field `EN` reader - Internal. Only to be used through TI provided API."]
pub type EnR = crate::BitReader;
#[doc = "Field `EN` writer - Internal. Only to be used through TI provided API."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<TdctrigcntcfgSpec> {
        EnW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdctrigcntcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdctrigcntcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdctrigcntcfgSpec;
impl crate::RegisterSpec for TdctrigcntcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdctrigcntcfg::R`](R) reader structure"]
impl crate::Readable for TdctrigcntcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`tdctrigcntcfg::W`](W) writer structure"]
impl crate::Writable for TdctrigcntcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TDCTRIGCNTCFG to value 0"]
impl crate::Resettable for TdctrigcntcfgSpec {
    const RESET_VALUE: u32 = 0;
}
