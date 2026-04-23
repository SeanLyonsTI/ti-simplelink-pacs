#[doc = "Register `DCIDR0` reader"]
pub type R = crate::R<Dcidr0Spec>;
#[doc = "Register `DCIDR0` writer"]
pub type W = crate::W<Dcidr0Spec>;
#[doc = "Field `PRMBL_0` reader - See CoreSight Architecture Specification"]
pub type Prmbl0R = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:7 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn prmbl_0(&self) -> Prmbl0R {
        Prmbl0R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcidr0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcidr0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dcidr0Spec;
impl crate::RegisterSpec for Dcidr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcidr0::R`](R) reader structure"]
impl crate::Readable for Dcidr0Spec {}
#[doc = "`write(|w| ..)` method takes [`dcidr0::W`](W) writer structure"]
impl crate::Writable for Dcidr0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DCIDR0 to value 0x0d"]
impl crate::Resettable for Dcidr0Spec {
    const RESET_VALUE: u32 = 0x0d;
}
