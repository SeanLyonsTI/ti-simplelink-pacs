#[doc = "Register `DPIDR2` reader"]
pub type R = crate::R<Dpidr2Spec>;
#[doc = "Register `DPIDR2` writer"]
pub type W = crate::W<Dpidr2Spec>;
#[doc = "Field `DES_1` reader - See CoreSight Architecture Specification"]
pub type Des1R = crate::FieldReader;
#[doc = "Field `JEDEC` reader - See CoreSight Architecture Specification"]
pub type JedecR = crate::BitReader;
#[doc = "Field `REVISION` reader - See CoreSight Architecture Specification"]
pub type RevisionR = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:2 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn des_1(&self) -> Des1R {
        Des1R::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn jedec(&self) -> JedecR {
        JedecR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - See CoreSight Architecture Specification"]
    #[inline(always)]
    pub fn revision(&self) -> RevisionR {
        RevisionR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dpidr2Spec;
impl crate::RegisterSpec for Dpidr2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpidr2::R`](R) reader structure"]
impl crate::Readable for Dpidr2Spec {}
#[doc = "`write(|w| ..)` method takes [`dpidr2::W`](W) writer structure"]
impl crate::Writable for Dpidr2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DPIDR2 to value 0x0b"]
impl crate::Resettable for Dpidr2Spec {
    const RESET_VALUE: u32 = 0x0b;
}
