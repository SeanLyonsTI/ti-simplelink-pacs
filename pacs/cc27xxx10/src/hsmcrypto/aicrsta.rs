#[doc = "Register `AICRSTA` reader"]
pub type R = crate::R<AicrstaSpec>;
#[doc = "Field `MB1FREE` reader - Mailbox 1 Free Interrupt Status"]
pub type Mb1freeR = crate::BitReader;
#[doc = "Field `MB1DONE` reader - Mailbox 1 Token done Interrupt Status"]
pub type Mb1doneR = crate::BitReader;
#[doc = "Field `MB2FREE` reader - Mailbox 2 Free Interrupt Status"]
pub type Mb2freeR = crate::BitReader;
#[doc = "Field `MB2DONE` reader - Mailbox 2 Token Done Interrupt Status"]
pub type Mb2doneR = crate::BitReader;
#[doc = "Field `MBLNKABL` reader - Mailbox Linkable Interrupt Status. Indicates one or more mailbox can be linked"]
pub type MblnkablR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Mailbox 1 Free Interrupt Status"]
    #[inline(always)]
    pub fn mb1free(&self) -> Mb1freeR {
        Mb1freeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Mailbox 1 Token done Interrupt Status"]
    #[inline(always)]
    pub fn mb1done(&self) -> Mb1doneR {
        Mb1doneR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Mailbox 2 Free Interrupt Status"]
    #[inline(always)]
    pub fn mb2free(&self) -> Mb2freeR {
        Mb2freeR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Mailbox 2 Token Done Interrupt Status"]
    #[inline(always)]
    pub fn mb2done(&self) -> Mb2doneR {
        Mb2doneR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Mailbox Linkable Interrupt Status. Indicates one or more mailbox can be linked"]
    #[inline(always)]
    pub fn mblnkabl(&self) -> MblnkablR {
        MblnkablR::new(((self.bits >> 4) & 1) != 0)
    }
}
#[doc = "AIC Raw Source Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicrsta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AicrstaSpec;
impl crate::RegisterSpec for AicrstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aicrsta::R`](R) reader structure"]
impl crate::Readable for AicrstaSpec {}
#[doc = "`reset()` method sets AICRSTA to value 0x1f"]
impl crate::Resettable for AicrstaSpec {
    const RESET_VALUE: u32 = 0x1f;
}
