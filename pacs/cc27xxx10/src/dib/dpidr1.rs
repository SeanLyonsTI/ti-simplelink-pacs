#[doc = "Register `DPIDR1` reader"]
pub type R = crate::R<Dpidr1Spec>;
#[doc = "Register `DPIDR1` writer"]
pub type W = crate::W<Dpidr1Spec>;
#[doc = "Field `PART_1` reader - See CoreSight Architecture Specification"]
pub type Part1R = crate::FieldReader;
#[doc = "Field `DES_0` reader - See CoreSight Architecture Specification"]
pub type Des0R = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:3 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn part_1(&self) -> Part1R {
        Part1R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn des_0(&self) -> Des0R {
        Des0R::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dpidr1Spec;
impl crate::RegisterSpec for Dpidr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpidr1::R`](R) reader structure"]
impl crate::Readable for Dpidr1Spec {}
#[doc = "`write(|w| ..)` method takes [`dpidr1::W`](W) writer structure"]
impl crate::Writable for Dpidr1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DPIDR1 to value 0xbd"]
impl crate::Resettable for Dpidr1Spec {
    const RESET_VALUE: u32 = 0xbd;
}
