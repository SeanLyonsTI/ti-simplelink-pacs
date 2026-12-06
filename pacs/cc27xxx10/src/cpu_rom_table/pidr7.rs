#[doc = "Register `PIDR7` reader"]
pub type R = crate::R<Pidr7Spec>;
#[doc = "Register `PIDR7` writer"]
pub type W = crate::W<Pidr7Spec>;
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
#[doc = "CoreSight Periperal ID7\n\nYou can [`read`](crate::Reg::read) this register and get [`pidr7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pidr7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pidr7Spec;
impl crate::RegisterSpec for Pidr7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pidr7::R`](R) reader structure"]
impl crate::Readable for Pidr7Spec {}
#[doc = "`write(|w| ..)` method takes [`pidr7::W`](W) writer structure"]
impl crate::Writable for Pidr7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PIDR7 to value 0"]
impl crate::Resettable for Pidr7Spec {}
