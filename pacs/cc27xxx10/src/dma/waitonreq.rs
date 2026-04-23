#[doc = "Register `WAITONREQ` reader"]
pub type R = crate::R<WaitonreqSpec>;
#[doc = "Field `CHNLSTATUS` reader - Channel wait on request status: Bit \\[Ch\\]
= 0: Once uDMA receives a single or burst request on channel Ch, this channel may come out of active state even if request is still present. Bit \\[Ch\\]
= 1: Once uDMA receives a single or burst request on channel Ch, it keeps channel Ch in active state until the requests are deasserted. This handshake is necessary for channels where the requester is in an asynchronous domain or can run at slower clock speed than uDMA"]
pub type ChnlstatusR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:11 - Channel wait on request status: Bit \\[Ch\\]
= 0: Once uDMA receives a single or burst request on channel Ch, this channel may come out of active state even if request is still present. Bit \\[Ch\\]
= 1: Once uDMA receives a single or burst request on channel Ch, it keeps channel Ch in active state until the requests are deasserted. This handshake is necessary for channels where the requester is in an asynchronous domain or can run at slower clock speed than uDMA"]
    #[inline(always)]
    pub fn chnlstatus(&self) -> ChnlstatusR {
        ChnlstatusR::new((self.bits & 0x0fff) as u16)
    }
}
#[doc = "Channel Wait On Request Status Register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`waitonreq::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WaitonreqSpec;
impl crate::RegisterSpec for WaitonreqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`waitonreq::R`](R) reader structure"]
impl crate::Readable for WaitonreqSpec {}
#[doc = "`reset()` method sets WAITONREQ to value 0x0fff"]
impl crate::Resettable for WaitonreqSpec {
    const RESET_VALUE: u32 = 0x0fff;
}
