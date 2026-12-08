#[doc = "Register `DPIDR3` reader"]
pub type R = crate::R<Dpidr3Spec>;
#[doc = "Register `DPIDR3` writer"]
pub type W = crate::W<Dpidr3Spec>;
#[doc = "Field `CMOD` reader - See CoreSight Architecture Specification"]
pub type CmodR = crate::FieldReader;
#[doc = "Field `REVAND` reader - See CoreSight Architecture Specification"]
pub type RevandR = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:3 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn cmod(&self) -> CmodR {
        CmodR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn revand(&self) -> RevandR {
        RevandR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::Reg::read) this register and get [`dpidr3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dpidr3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dpidr3Spec;
impl crate::RegisterSpec for Dpidr3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpidr3::R`](R) reader structure"]
impl crate::Readable for Dpidr3Spec {}
#[doc = "`write(|w| ..)` method takes [`dpidr3::W`](W) writer structure"]
impl crate::Writable for Dpidr3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DPIDR3 to value 0"]
impl crate::Resettable for Dpidr3Spec {}
