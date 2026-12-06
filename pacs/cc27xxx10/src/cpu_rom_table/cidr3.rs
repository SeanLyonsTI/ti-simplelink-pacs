#[doc = "Register `CIDR3` reader"]
pub type R = crate::R<Cidr3Spec>;
#[doc = "Register `CIDR3` writer"]
pub type W = crate::W<Cidr3Spec>;
#[doc = "Field `PRMBL_3` reader - Preamble\\[3\\]. Contains bits\\[31:24\\] of the component identification code."]
pub type Prmbl3R = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:7 - Preamble\\[3\\]. Contains bits\\[31:24\\] of the component identification code."]
    #[inline(always)]
    pub fn prmbl_3(&self) -> Prmbl3R {
        Prmbl3R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {}
#[doc = "CoreSight Component ID3\n\nYou can [`read`](crate::Reg::read) this register and get [`cidr3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cidr3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cidr3Spec;
impl crate::RegisterSpec for Cidr3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cidr3::R`](R) reader structure"]
impl crate::Readable for Cidr3Spec {}
#[doc = "`write(|w| ..)` method takes [`cidr3::W`](W) writer structure"]
impl crate::Writable for Cidr3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CIDR3 to value 0xb1"]
impl crate::Resettable for Cidr3Spec {
    const RESET_VALUE: u32 = 0xb1;
}
