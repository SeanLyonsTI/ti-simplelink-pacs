#[doc = "Register `LFOSCCTL` reader"]
pub type R = crate::R<LfoscctlSpec>;
#[doc = "Register `LFOSCCTL` writer"]
pub type W = crate::W<LfoscctlSpec>;
#[doc = "Field `EN` reader - LFOSC enable"]
pub type EnR = crate::BitReader;
#[doc = "Field `EN` writer - LFOSC enable"]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - LFOSC enable"]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - LFOSC enable"]
    #[inline(always)]
    pub fn en(&mut self) -> EnW<'_, LfoscctlSpec> {
        EnW::new(self, 0)
    }
}
#[doc = "Low frequency oscillator control\n\nYou can [`read`](crate::Reg::read) this register and get [`lfoscctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lfoscctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LfoscctlSpec;
impl crate::RegisterSpec for LfoscctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lfoscctl::R`](R) reader structure"]
impl crate::Readable for LfoscctlSpec {}
#[doc = "`write(|w| ..)` method takes [`lfoscctl::W`](W) writer structure"]
impl crate::Writable for LfoscctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LFOSCCTL to value 0"]
impl crate::Resettable for LfoscctlSpec {}
