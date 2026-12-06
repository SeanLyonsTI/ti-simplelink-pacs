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
    pub fn en(&mut self) -> EnW<'_, TdctrigcntcfgSpec> {
        EnW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`tdctrigcntcfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tdctrigcntcfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdctrigcntcfgSpec;
impl crate::RegisterSpec for TdctrigcntcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdctrigcntcfg::R`](R) reader structure"]
impl crate::Readable for TdctrigcntcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`tdctrigcntcfg::W`](W) writer structure"]
impl crate::Writable for TdctrigcntcfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TDCTRIGCNTCFG to value 0"]
impl crate::Resettable for TdctrigcntcfgSpec {}
