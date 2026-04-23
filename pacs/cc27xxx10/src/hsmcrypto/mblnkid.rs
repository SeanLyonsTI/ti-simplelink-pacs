#[doc = "Register `MBLNKID` reader"]
pub type R = crate::R<MblnkidSpec>;
#[doc = "Field `MB1LNKID` reader - Host cpu_id of the Host linked to the Mailbox 1"]
pub type Mb1lnkidR = crate::FieldReader;
#[doc = "Field `MB1PACC` reader - 0: Mailbox 1 can be accessed by the Host using protected or non-protected access. 1: Mailbox 1 is only accessible if the Host uses protected access."]
pub type Mb1paccR = crate::BitReader;
#[doc = "Field `MB2LNKID` reader - Host cpu_id of the Host linked to the Mailbox 2"]
pub type Mb2lnkidR = crate::FieldReader;
#[doc = "Field `MB2PACC` reader - 0: Mailbox 2 can be accessed by the Host using protected or non-protected access. 1: Mailbox 2 is only accessible if the Host uses protected access."]
pub type Mb2paccR = crate::BitReader;
impl R {
    #[doc = "Bits 0:2 - Host cpu_id of the Host linked to the Mailbox 1"]
    #[inline(always)]
    pub fn mb1lnkid(&self) -> Mb1lnkidR {
        Mb1lnkidR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - 0: Mailbox 1 can be accessed by the Host using protected or non-protected access. 1: Mailbox 1 is only accessible if the Host uses protected access."]
    #[inline(always)]
    pub fn mb1pacc(&self) -> Mb1paccR {
        Mb1paccR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - Host cpu_id of the Host linked to the Mailbox 2"]
    #[inline(always)]
    pub fn mb2lnkid(&self) -> Mb2lnkidR {
        Mb2lnkidR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - 0: Mailbox 2 can be accessed by the Host using protected or non-protected access. 1: Mailbox 2 is only accessible if the Host uses protected access."]
    #[inline(always)]
    pub fn mb2pacc(&self) -> Mb2paccR {
        Mb2paccR::new(((self.bits >> 7) & 1) != 0)
    }
}
#[doc = "Mailbox Status - linked Host IDs Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mblnkid::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MblnkidSpec;
impl crate::RegisterSpec for MblnkidSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mblnkid::R`](R) reader structure"]
impl crate::Readable for MblnkidSpec {}
#[doc = "`reset()` method sets MBLNKID to value 0"]
impl crate::Resettable for MblnkidSpec {
    const RESET_VALUE: u32 = 0;
}
