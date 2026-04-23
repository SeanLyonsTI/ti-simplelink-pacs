#[doc = "Register `DPIDR0` reader"]
pub type R = crate::R<Dpidr0Spec>;
#[doc = "Register `DPIDR0` writer"]
pub type W = crate::W<Dpidr0Spec>;
#[doc = "Field `PART_0` reader - See CoreSight Architecture Specification"]
pub type Part0R = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:7 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn part_0(&self) -> Part0R {
        Part0R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dpidr0Spec;
impl crate::RegisterSpec for Dpidr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpidr0::R`](R) reader structure"]
impl crate::Readable for Dpidr0Spec {}
#[doc = "`write(|w| ..)` method takes [`dpidr0::W`](W) writer structure"]
impl crate::Writable for Dpidr0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DPIDR0 to value 0x21"]
impl crate::Resettable for Dpidr0Spec {
    const RESET_VALUE: u32 = 0x21;
}
