#[doc = "Register `DCIDR1` reader"]
pub type R = crate::R<Dcidr1Spec>;
#[doc = "Register `DCIDR1` writer"]
pub type W = crate::W<Dcidr1Spec>;
#[doc = "Field `PRMBL_1` reader - See CoreSight Architecture Specification"]
pub type Prmbl1R = crate::FieldReader;
#[doc = "Field `CLASS` reader - See CoreSight Architecture Specification"]
pub type ClassR = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:3 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn prmbl_1(&self) -> Prmbl1R {
        Prmbl1R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn class(&self) -> ClassR {
        ClassR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcidr1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcidr1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dcidr1Spec;
impl crate::RegisterSpec for Dcidr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcidr1::R`](R) reader structure"]
impl crate::Readable for Dcidr1Spec {}
#[doc = "`write(|w| ..)` method takes [`dcidr1::W`](W) writer structure"]
impl crate::Writable for Dcidr1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DCIDR1 to value 0x90"]
impl crate::Resettable for Dcidr1Spec {
    const RESET_VALUE: u32 = 0x90;
}
