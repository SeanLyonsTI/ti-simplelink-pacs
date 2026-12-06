#[doc = "Register `DDEVTYPE` reader"]
pub type R = crate::R<DdevtypeSpec>;
#[doc = "Register `DDEVTYPE` writer"]
pub type W = crate::W<DdevtypeSpec>;
#[doc = "Field `MAJOR` reader - CoreSight major type"]
pub type MajorR = crate::FieldReader;
#[doc = "Field `SUB` reader - Component sub-type"]
pub type SubR = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:3 - CoreSight major type"]
    #[inline(always)]
    pub fn major(&self) -> MajorR {
        MajorR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Component sub-type"]
    #[inline(always)]
    pub fn sub(&self) -> SubR {
        SubR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::Reg::read) this register and get [`ddevtype::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ddevtype::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DdevtypeSpec;
impl crate::RegisterSpec for DdevtypeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ddevtype::R`](R) reader structure"]
impl crate::Readable for DdevtypeSpec {}
#[doc = "`write(|w| ..)` method takes [`ddevtype::W`](W) writer structure"]
impl crate::Writable for DdevtypeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DDEVTYPE to value 0"]
impl crate::Resettable for DdevtypeSpec {}
