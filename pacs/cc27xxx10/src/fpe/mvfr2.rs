#[doc = "Register `MVFR2` reader"]
pub type R = crate::R<Mvfr2Spec>;
#[doc = "Register `MVFR2` writer"]
pub type W = crate::W<Mvfr2Spec>;
#[doc = "Field `RES0_1` reader - Reserved, RES0"]
pub type Res0_1R = crate::FieldReader;
#[doc = "Field `FPMisc` reader - Indicates support for miscellaneous FP features"]
pub type FpmiscR = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:3 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0_1(&self) -> Res0_1R {
        Res0_1R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Indicates support for miscellaneous FP features"]
    #[inline(always)]
    pub fn fpmisc(&self) -> FpmiscR {
        FpmiscR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "Describes the features provided by the Floating-point Extension\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mvfr2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mvfr2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mvfr2Spec;
impl crate::RegisterSpec for Mvfr2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mvfr2::R`](R) reader structure"]
impl crate::Readable for Mvfr2Spec {}
#[doc = "`write(|w| ..)` method takes [`mvfr2::W`](W) writer structure"]
impl crate::Writable for Mvfr2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MVFR2 to value 0x40"]
impl crate::Resettable for Mvfr2Spec {
    const RESET_VALUE: u32 = 0x40;
}
