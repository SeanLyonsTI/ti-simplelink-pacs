#[doc = "Register `DPIDR6` reader"]
pub type R = crate::R<Dpidr6Spec>;
#[doc = "Register `DPIDR6` writer"]
pub type W = crate::W<Dpidr6Spec>;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new(self.bits)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr6::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr6::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dpidr6Spec;
impl crate::RegisterSpec for Dpidr6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpidr6::R`](R) reader structure"]
impl crate::Readable for Dpidr6Spec {}
#[doc = "`write(|w| ..)` method takes [`dpidr6::W`](W) writer structure"]
impl crate::Writable for Dpidr6Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DPIDR6 to value 0"]
impl crate::Resettable for Dpidr6Spec {
    const RESET_VALUE: u32 = 0;
}
