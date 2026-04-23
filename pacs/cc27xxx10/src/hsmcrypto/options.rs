#[doc = "Register `OPTIONS` reader"]
pub type R = crate::R<OptionsSpec>;
#[doc = "Field `NMB` reader - Number of Input/Output Mailbox pairs"]
pub type NmbR = crate::FieldReader;
#[doc = "Mailbox pair Size\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mbsize {
    #[doc = "3: 1024 Bytes"]
    Mb1024 = 3,
    #[doc = "2: 512 Bytes"]
    Mb512 = 2,
    #[doc = "1: 256 Bytes"]
    Mb256 = 1,
    #[doc = "0: 128 Bytes"]
    Mb128 = 0,
}
impl From<Mbsize> for u8 {
    #[inline(always)]
    fn from(variant: Mbsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mbsize {
    type Ux = u8;
}
impl crate::IsEnum for Mbsize {}
#[doc = "Field `MBSIZE` reader - Mailbox pair Size"]
pub type MbsizeR = crate::FieldReader<Mbsize>;
impl MbsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mbsize {
        match self.bits {
            3 => Mbsize::Mb1024,
            2 => Mbsize::Mb512,
            1 => Mbsize::Mb256,
            0 => Mbsize::Mb128,
            _ => unreachable!(),
        }
    }
    #[doc = "1024 Bytes"]
    #[inline(always)]
    pub fn is_mb1024(&self) -> bool {
        *self == Mbsize::Mb1024
    }
    #[doc = "512 Bytes"]
    #[inline(always)]
    pub fn is_mb512(&self) -> bool {
        *self == Mbsize::Mb512
    }
    #[doc = "256 Bytes"]
    #[inline(always)]
    pub fn is_mb256(&self) -> bool {
        *self == Mbsize::Mb256
    }
    #[doc = "128 Bytes"]
    #[inline(always)]
    pub fn is_mb128(&self) -> bool {
        *self == Mbsize::Mb128
    }
}
#[doc = "Field `HOSTID` reader - Bits to indicate which of the 8 possible HOSTID codes on the bus interface are active"]
pub type HostidR = crate::FieldReader;
#[doc = "Field `MASTERID` reader - Value of the HOSTID that designates the Master Host"]
pub type MasteridR = crate::FieldReader;
#[doc = "Field `MYID` reader - Host ID code for the Host that is reading this register"]
pub type MyidR = crate::FieldReader;
#[doc = "Field `MYIDSEC` reader - Indicates the current protection bit values of the Host actually reading the register"]
pub type MyidsecR = crate::BitReader;
#[doc = "Field `SHOST` reader - Bits to indicate which of the 8 possible HOSTID codes on the bus interface are active Hosts with secure access"]
pub type ShostR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:3 - Number of Input/Output Mailbox pairs"]
    #[inline(always)]
    pub fn nmb(&self) -> NmbR {
        NmbR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - Mailbox pair Size"]
    #[inline(always)]
    pub fn mbsize(&self) -> MbsizeR {
        MbsizeR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 8:15 - Bits to indicate which of the 8 possible HOSTID codes on the bus interface are active"]
    #[inline(always)]
    pub fn hostid(&self) -> HostidR {
        HostidR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:18 - Value of the HOSTID that designates the Master Host"]
    #[inline(always)]
    pub fn masterid(&self) -> MasteridR {
        MasteridR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 20:22 - Host ID code for the Host that is reading this register"]
    #[inline(always)]
    pub fn myid(&self) -> MyidR {
        MyidR::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bit 23 - Indicates the current protection bit values of the Host actually reading the register"]
    #[inline(always)]
    pub fn myidsec(&self) -> MyidsecR {
        MyidsecR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:31 - Bits to indicate which of the 8 possible HOSTID codes on the bus interface are active Hosts with secure access"]
    #[inline(always)]
    pub fn shost(&self) -> ShostR {
        ShostR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "Configured options(1)\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`options::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OptionsSpec;
impl crate::RegisterSpec for OptionsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`options::R`](R) reader structure"]
impl crate::Readable for OptionsSpec {}
#[doc = "`reset()` method sets OPTIONS to value 0x0390_0312"]
impl crate::Resettable for OptionsSpec {
    const RESET_VALUE: u32 = 0x0390_0312;
}
