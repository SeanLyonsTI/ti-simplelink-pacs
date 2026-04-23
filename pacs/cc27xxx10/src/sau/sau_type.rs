#[doc = "Register `SAU_TYPE` reader"]
pub type R = crate::R<SauTypeSpec>;
#[doc = "Register `SAU_TYPE` writer"]
pub type W = crate::W<SauTypeSpec>;
#[doc = "Field `SREGION` reader - The number of implemented SAU regions"]
pub type SregionR = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:7 - The number of implemented SAU regions"]
    #[inline(always)]
    pub fn sregion(&self) -> SregionR {
        SregionR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "Indicates the number of regions implemented by the Security Attribution Unit\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sau_type::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sau_type::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SauTypeSpec;
impl crate::RegisterSpec for SauTypeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sau_type::R`](R) reader structure"]
impl crate::Readable for SauTypeSpec {}
#[doc = "`write(|w| ..)` method takes [`sau_type::W`](W) writer structure"]
impl crate::Writable for SauTypeSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SAU_TYPE to value 0x04"]
impl crate::Resettable for SauTypeSpec {
    const RESET_VALUE: u32 = 0x04;
}
