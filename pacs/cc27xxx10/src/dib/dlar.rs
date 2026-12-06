#[doc = "Register `DLAR` reader"]
pub type R = crate::R<DlarSpec>;
#[doc = "Register `DLAR` writer"]
pub type W = crate::W<DlarSpec>;
#[doc = "Field `KEY` reader - Indicates whether Non-secure invasive debug is allowed"]
pub type KeyR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Indicates whether Non-secure invasive debug is allowed"]
    #[inline(always)]
    pub fn key(&self) -> KeyR {
        KeyR::new((self.bits & 1) != 0)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::Reg::read) this register and get [`dlar::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dlar::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DlarSpec;
impl crate::RegisterSpec for DlarSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dlar::R`](R) reader structure"]
impl crate::Readable for DlarSpec {}
#[doc = "`write(|w| ..)` method takes [`dlar::W`](W) writer structure"]
impl crate::Writable for DlarSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DLAR to value 0"]
impl crate::Resettable for DlarSpec {}
