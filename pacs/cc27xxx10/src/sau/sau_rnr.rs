#[doc = "Register `SAU_RNR` reader"]
pub type R = crate::R<SauRnrSpec>;
#[doc = "Register `SAU_RNR` writer"]
pub type W = crate::W<SauRnrSpec>;
#[doc = "Field `REGION` reader - Indicates the SAU region accessed by SAU_RBAR and SAU_RLAR"]
pub type RegionR = crate::FieldReader;
#[doc = "Field `REGION` writer - Indicates the SAU region accessed by SAU_RBAR and SAU_RLAR"]
pub type RegionW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:7 - Indicates the SAU region accessed by SAU_RBAR and SAU_RLAR"]
    #[inline(always)]
    pub fn region(&self) -> RegionR {
        RegionR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:7 - Indicates the SAU region accessed by SAU_RBAR and SAU_RLAR"]
    #[inline(always)]
    #[must_use]
    pub fn region(&mut self) -> RegionW<SauRnrSpec> {
        RegionW::new(self, 0)
    }
}
#[doc = "Selects the region currently accessed by SAU_RBAR and SAU_RLAR\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sau_rnr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sau_rnr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SauRnrSpec;
impl crate::RegisterSpec for SauRnrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sau_rnr::R`](R) reader structure"]
impl crate::Readable for SauRnrSpec {}
#[doc = "`write(|w| ..)` method takes [`sau_rnr::W`](W) writer structure"]
impl crate::Writable for SauRnrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SAU_RNR to value 0"]
impl crate::Resettable for SauRnrSpec {
    const RESET_VALUE: u32 = 0;
}
