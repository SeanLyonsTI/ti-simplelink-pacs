#[doc = "Register `DPIDR4` reader"]
pub type R = crate::R<Dpidr4Spec>;
#[doc = "Register `DPIDR4` writer"]
pub type W = crate::W<Dpidr4Spec>;
#[doc = "Field `DES_2` reader - See CoreSight Architecture Specification"]
pub type Des2R = crate::FieldReader;
#[doc = "Field `SIZE` reader - See CoreSight Architecture Specification"]
pub type SizeR = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:3 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn des_2(&self) -> Des2R {
        Des2R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn size(&self) -> SizeR {
        SizeR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr4::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr4::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dpidr4Spec;
impl crate::RegisterSpec for Dpidr4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpidr4::R`](R) reader structure"]
impl crate::Readable for Dpidr4Spec {}
#[doc = "`write(|w| ..)` method takes [`dpidr4::W`](W) writer structure"]
impl crate::Writable for Dpidr4Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DPIDR4 to value 0x04"]
impl crate::Resettable for Dpidr4Spec {
    const RESET_VALUE: u32 = 0x04;
}
