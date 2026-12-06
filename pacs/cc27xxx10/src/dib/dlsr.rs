#[doc = "Register `DLSR` reader"]
pub type R = crate::R<DlsrSpec>;
#[doc = "Register `DLSR` writer"]
pub type W = crate::W<DlsrSpec>;
#[doc = "Field `SLI` reader - Indicates whether Non-secure invasive debug is allowed"]
pub type SliR = crate::BitReader;
#[doc = "Field `SLK` reader - Indicates whether Non-secure non-invasive debug is allowed"]
pub type SlkR = crate::BitReader;
#[doc = "Field `nTT` reader - Indicates whether Secure invasive debug is implemented and allowed"]
pub type NTtR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Indicates whether Non-secure invasive debug is allowed"]
    #[inline(always)]
    pub fn sli(&self) -> SliR {
        SliR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Indicates whether Non-secure non-invasive debug is allowed"]
    #[inline(always)]
    pub fn slk(&self) -> SlkR {
        SlkR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Indicates whether Secure invasive debug is implemented and allowed"]
    #[inline(always)]
    pub fn n_tt(&self) -> NTtR {
        NTtR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::Reg::read) this register and get [`dlsr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dlsr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DlsrSpec;
impl crate::RegisterSpec for DlsrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dlsr::R`](R) reader structure"]
impl crate::Readable for DlsrSpec {}
#[doc = "`write(|w| ..)` method takes [`dlsr::W`](W) writer structure"]
impl crate::Writable for DlsrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DLSR to value 0x4770_2a04"]
impl crate::Resettable for DlsrSpec {
    const RESET_VALUE: u32 = 0x4770_2a04;
}
