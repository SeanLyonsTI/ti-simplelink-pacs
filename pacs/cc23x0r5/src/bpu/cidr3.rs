#[doc = "Register `CIDR3` reader"]
pub type R = crate::R<Cidr3Spec>;
#[doc = "Register `CIDR3` writer"]
pub type W = crate::W<Cidr3Spec>;
#[doc = "Field `PRMBL_3` reader - Contains bits \\[31:24\\] of the component identification"]
pub type Prmbl3R = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Contains bits \\[31:24\\] of the component identification"]
    #[inline(always)]
    pub fn prmbl_3(&self) -> Prmbl3R {
        Prmbl3R::new((self.bits & 0xff) as u8)
    }
}
impl W {}
#[doc = "Component ID Register 3 A component identification register, that indicates that the identification registers are present.\n\nYou can [`read`](crate::Reg::read) this register and get [`cidr3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cidr3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
