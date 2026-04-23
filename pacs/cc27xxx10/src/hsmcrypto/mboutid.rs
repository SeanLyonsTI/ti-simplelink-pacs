#[doc = "Register `MBOUTID` reader"]
pub type R = crate::R<MboutidSpec>;
#[doc = "Field `MB1ID` reader - HostID of the Host allowed to read a result from the Mailbox 1"]
pub type Mb1idR = crate::FieldReader;
#[doc = "Field `MB1PACC` reader - 0: Output mailbox 1 can be accessed by the Host using protected or non-protected access. 1: Output mailbox 1 is only accessible if the Host uses protected access."]
pub type Mb1paccR = crate::BitReader;
#[doc = "Field `MB2ID` reader - Host cpu_id of the Host allowed to read a result from the Mailbox 2"]
pub type Mb2idR = crate::FieldReader;
#[doc = "Field `MB2PACC` reader - 0: Output mailbox 2 can be accessed by the Host using protected or non-protected access. 1: Output mailbox 2 is only accessible if the Host uses protected access."]
pub type Mb2paccR = crate::BitReader;
impl R {
    #[doc = "Bits 0:2 - HostID of the Host allowed to read a result from the Mailbox 1"]
    #[inline(always)]
    pub fn mb1id(&self) -> Mb1idR {
        Mb1idR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - 0: Output mailbox 1 can be accessed by the Host using protected or non-protected access. 1: Output mailbox 1 is only accessible if the Host uses protected access."]
    #[inline(always)]
    pub fn mb1pacc(&self) -> Mb1paccR {
        Mb1paccR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - Host cpu_id of the Host allowed to read a result from the Mailbox 2"]
    #[inline(always)]
    pub fn mb2id(&self) -> Mb2idR {
        Mb2idR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - 0: Output mailbox 2 can be accessed by the Host using protected or non-protected access. 1: Output mailbox 2 is only accessible if the Host uses protected access."]
    #[inline(always)]
    pub fn mb2pacc(&self) -> Mb2paccR {
        Mb2paccR::new(((self.bits >> 7) & 1) != 0)
    }
}
#[doc = "Mailbox Status - output Host IDs Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mboutid::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MboutidSpec;
impl crate::RegisterSpec for MboutidSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mboutid::R`](R) reader structure"]
impl crate::Readable for MboutidSpec {}
#[doc = "`reset()` method sets MBOUTID to value 0"]
impl crate::Resettable for MboutidSpec {
    const RESET_VALUE: u32 = 0;
}
