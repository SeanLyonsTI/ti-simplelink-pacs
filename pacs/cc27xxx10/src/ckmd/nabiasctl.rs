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
    #[must_use]
    pub fn en(&mut self) -> EnW<NabiasctlSpec> {
        EnW::new(self, 0)
    }
}
#[doc = "Nanoamp-bias control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`nabiasctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`nabiasctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NabiasctlSpec;
impl crate::RegisterSpec for NabiasctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`nabiasctl::R`](R) reader structure"]
impl crate::Readable for NabiasctlSpec {}
#[doc = "`write(|w| ..)` method takes [`nabiasctl::W`](W) writer structure"]
impl crate::Writable for NabiasctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets NABIASCTL to value 0"]
impl crate::Resettable for NabiasctlSpec {
    const RESET_VALUE: u32 = 0;
}
