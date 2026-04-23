#[doc = "Register `DAUTHSTATUS` reader"]
pub type R = crate::R<DauthstatusSpec>;
#[doc = "Register `DAUTHSTATUS` writer"]
pub type W = crate::W<DauthstatusSpec>;
#[doc = "Field `NSID` reader - Indicates whether Non-secure invasive debug is allowed"]
pub type NsidR = crate::BitReader;
#[doc = "Field `NSNID` reader - Indicates whether Non-secure non-invasive debug is allowed"]
pub type NsnidR = crate::BitReader;
#[doc = "Field `SID` reader - Indicates whether Secure invasive debug is implemented and allowed"]
pub type SidR = crate::BitReader;
#[doc = "Field `SNID` reader - Indicates whether Secure non-invasive debug is implemented and allowed"]
pub type SnidR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Indicates whether Non-secure invasive debug is allowed"]
    #[inline(always)]
    pub fn nsid(&self) -> NsidR {
        NsidR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Indicates whether Non-secure non-invasive debug is allowed"]
    #[inline(always)]
    pub fn nsnid(&self) -> NsnidR {
        NsnidR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Indicates whether Secure invasive debug is implemented and allowed"]
    #[inline(always)]
    pub fn sid(&self) -> SidR {
        SidR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Indicates whether Secure non-invasive debug is implemented and allowed"]
    #[inline(always)]
    pub fn snid(&self) -> SnidR {
        SnidR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {}
#[doc = "Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dauthstatus::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dauthstatus::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DauthstatusSpec;
impl crate::RegisterSpec for DauthstatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dauthstatus::R`](R) reader structure"]
impl crate::Readable for DauthstatusSpec {}
#[doc = "`write(|w| ..)` method takes [`dauthstatus::W`](W) writer structure"]
impl crate::Writable for DauthstatusSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DAUTHSTATUS to value 0x4770_2a04"]
impl crate::Resettable for DauthstatusSpec {
    const RESET_VALUE: u32 = 0x4770_2a04;
}
