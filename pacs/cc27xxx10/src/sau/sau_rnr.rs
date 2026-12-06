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
    pub fn region(&mut self) -> RegionW<'_, SauRnrSpec> {
        RegionW::new(self, 0)
    }
}
#[doc = "Selects the region currently accessed by SAU_RBAR and SAU_RLAR\n\nYou can [`read`](crate::Reg::read) this register and get [`sau_rnr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sau_rnr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SauRnrSpec;
impl crate::RegisterSpec for SauRnrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sau_rnr::R`](R) reader structure"]
impl crate::Readable for SauRnrSpec {}
#[doc = "`write(|w| ..)` method takes [`sau_rnr::W`](W) writer structure"]
impl crate::Writable for SauRnrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SAU_RNR to value 0"]
impl crate::Resettable for SauRnrSpec {}
