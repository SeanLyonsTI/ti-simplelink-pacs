#[doc = "Register `NABIASCTL` reader"]
pub type R = crate::R<NabiasctlSpec>;
#[doc = "Register `NABIASCTL` writer"]
pub type W = crate::W<NabiasctlSpec>;
#[doc = "Field `EN` reader - Enable nanoamp-bias"]
pub type EnR = crate::BitReader;
#[doc = "Field `EN` writer - Enable nanoamp-bias"]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Enable nanoamp-bias"]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enable nanoamp-bias"]
    #[inline(always)]
    pub fn en(&mut self) -> EnW<'_, NabiasctlSpec> {
        EnW::new(self, 0)
    }
}
#[doc = "Nanoamp-bias control\n\nYou can [`read`](crate::Reg::read) this register and get [`nabiasctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nabiasctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NabiasctlSpec;
impl crate::RegisterSpec for NabiasctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`nabiasctl::R`](R) reader structure"]
impl crate::Readable for NabiasctlSpec {}
#[doc = "`write(|w| ..)` method takes [`nabiasctl::W`](W) writer structure"]
impl crate::Writable for NabiasctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NABIASCTL to value 0"]
impl crate::Resettable for NabiasctlSpec {}
