#[doc = "Register `AICENSTA` reader"]
pub type R = crate::R<AicenstaSpec>;
#[doc = "Field `MB1FREE` reader - Mailbox 1 Free Interrupt Enable Status"]
pub type Mb1freeR = crate::BitReader;
#[doc = "Field `MB1DONE` reader - MailBox 1 Token Done Interrupt Enable Status"]
pub type Mb1doneR = crate::BitReader;
#[doc = "Field `MB2FREE` reader - MailBox 2 Free Interrupt Enable Status"]
pub type Mb2freeR = crate::BitReader;
#[doc = "Field `MB2DONE` reader - Mailbox 2 Done Interrupt Enable Status"]
pub type Mb2doneR = crate::BitReader;
#[doc = "Field `MBLNKABL` reader - Mailbox Linkable Interrupt Enable Status"]
pub type MblnkablR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Mailbox 1 Free Interrupt Enable Status"]
    #[inline(always)]
    pub fn mb1free(&self) -> Mb1freeR {
        Mb1freeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - MailBox 1 Token Done Interrupt Enable Status"]
    #[inline(always)]
    pub fn mb1done(&self) -> Mb1doneR {
        Mb1doneR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - MailBox 2 Free Interrupt Enable Status"]
    #[inline(always)]
    pub fn mb2free(&self) -> Mb2freeR {
        Mb2freeR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Mailbox 2 Done Interrupt Enable Status"]
    #[inline(always)]
    pub fn mb2done(&self) -> Mb2doneR {
        Mb2doneR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Mailbox Linkable Interrupt Enable Status"]
    #[inline(always)]
    pub fn mblnkabl(&self) -> MblnkablR {
        MblnkablR::new(((self.bits >> 4) & 1) != 0)
    }
}
#[doc = "AIC Enabled Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicensta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AicenstaSpec;
impl crate::RegisterSpec for AicenstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aicensta::R`](R) reader structure"]
impl crate::Readable for AicenstaSpec {}
#[doc = "`reset()` method sets AICENSTA to value 0"]
impl crate::Resettable for AicenstaSpec {
    const RESET_VALUE: u32 = 0;
}
