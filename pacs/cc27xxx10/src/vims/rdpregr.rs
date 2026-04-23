#[doc = "Register `RDPREGR` reader"]
pub type R = crate::R<RdpregrSpec>;
#[doc = "Register `RDPREGR` writer"]
pub type W = crate::W<RdpregrSpec>;
#[doc = "Field `ENGR` reader - ENGR read protection configuration."]
pub type EngrR = crate::BitReader;
#[doc = "Field `ENGR` writer - ENGR read protection configuration."]
pub type EngrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - ENGR read protection configuration."]
    #[inline(always)]
    pub fn engr(&self) -> EngrR {
        EngrR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - ENGR read protection configuration."]
    #[inline(always)]
    #[must_use]
    pub fn engr(&mut self) -> EngrW<RdpregrSpec> {
        EngrW::new(self, 0)
    }
}
#[doc = "Read Protect ENGR. This register is sticky 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rdpregr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdpregr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdpregrSpec;
impl crate::RegisterSpec for RdpregrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rdpregr::R`](R) reader structure"]
impl crate::Readable for RdpregrSpec {}
#[doc = "`write(|w| ..)` method takes [`rdpregr::W`](W) writer structure"]
impl crate::Writable for RdpregrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RDPREGR to value 0x01"]
impl crate::Resettable for RdpregrSpec {
    const RESET_VALUE: u32 = 0x01;
}
