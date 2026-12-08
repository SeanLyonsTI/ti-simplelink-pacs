#[doc = "Register `DPIDR5` reader"]
pub type R = crate::R<Dpidr5Spec>;
#[doc = "Register `DPIDR5` writer"]
pub type W = crate::W<Dpidr5Spec>;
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
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::Reg::read) this register and get [`dpidr5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dpidr5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dpidr5Spec;
impl crate::RegisterSpec for Dpidr5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpidr5::R`](R) reader structure"]
impl crate::Readable for Dpidr5Spec {}
#[doc = "`write(|w| ..)` method takes [`dpidr5::W`](W) writer structure"]
impl crate::Writable for Dpidr5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DPIDR5 to value 0"]
impl crate::Resettable for Dpidr5Spec {}
