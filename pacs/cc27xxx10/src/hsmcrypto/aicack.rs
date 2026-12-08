#[doc = "Register `AICACK` writer"]
pub type W = crate::W<AicackSpec>;
#[doc = "Mailbox 1 Free Interrupt Acknowledge\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1free {
    #[doc = "1: Interrupt Ack"]
    Ack = 1,
}
impl From<Mb1free> for bool {
    #[inline(always)]
    fn from(variant: Mb1free) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1FREE` writer - Mailbox 1 Free Interrupt Acknowledge"]
pub type Mb1freeW<'a, REG> = crate::BitWriter<'a, REG, Mb1free>;
impl<'a, REG> Mb1freeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt Ack"]
    #[inline(always)]
    pub fn ack(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1free::Ack)
    }
}
#[doc = "MailBox 1 Token Done Interrupt Acknowledge\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1done {
    #[doc = "1: Interrupt Ack"]
    Ack = 1,
}
impl From<Mb1done> for bool {
    #[inline(always)]
    fn from(variant: Mb1done) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1DONE` writer - MailBox 1 Token Done Interrupt Acknowledge"]
pub type Mb1doneW<'a, REG> = crate::BitWriter<'a, REG, Mb1done>;
impl<'a, REG> Mb1doneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt Ack"]
    #[inline(always)]
    pub fn ack(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1done::Ack)
    }
}
#[doc = "MailBox 2 Free Interrupt Acknowledge\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2free {
    #[doc = "1: Interrupt Ack"]
    Ack = 1,
}
impl From<Mb2free> for bool {
    #[inline(always)]
    fn from(variant: Mb2free) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2FREE` writer - MailBox 2 Free Interrupt Acknowledge"]
pub type Mb2freeW<'a, REG> = crate::BitWriter<'a, REG, Mb2free>;
impl<'a, REG> Mb2freeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt Ack"]
    #[inline(always)]
    pub fn ack(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2free::Ack)
    }
}
#[doc = "Mailbox 2 Done Interrupt Acknowledge\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2done {
    #[doc = "1: Interrupt Ack"]
    Ack = 1,
}
impl From<Mb2done> for bool {
    #[inline(always)]
    fn from(variant: Mb2done) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2DONE` writer - Mailbox 2 Done Interrupt Acknowledge"]
pub type Mb2doneW<'a, REG> = crate::BitWriter<'a, REG, Mb2done>;
impl<'a, REG> Mb2doneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt Ack"]
    #[inline(always)]
    pub fn ack(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2done::Ack)
    }
}
#[doc = "Mailbox Linkable Interrupt Acknowledge\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mblnkabl {
    #[doc = "1: Interrupt Ack"]
    Ack = 1,
}
impl From<Mblnkabl> for bool {
    #[inline(always)]
    fn from(variant: Mblnkabl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MBLNKABL` writer - Mailbox Linkable Interrupt Acknowledge"]
pub type MblnkablW<'a, REG> = crate::BitWriter<'a, REG, Mblnkabl>;
impl<'a, REG> MblnkablW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt Ack"]
    #[inline(always)]
    pub fn ack(self) -> &'a mut crate::W<REG> {
        self.variant(Mblnkabl::Ack)
    }
}
impl W {
    #[doc = "Bit 0 - Mailbox 1 Free Interrupt Acknowledge"]
    #[inline(always)]
    pub fn mb1free(&mut self) -> Mb1freeW<'_, AicackSpec> {
        Mb1freeW::new(self, 0)
    }
    #[doc = "Bit 1 - MailBox 1 Token Done Interrupt Acknowledge"]
    #[inline(always)]
    pub fn mb1done(&mut self) -> Mb1doneW<'_, AicackSpec> {
        Mb1doneW::new(self, 1)
    }
    #[doc = "Bit 2 - MailBox 2 Free Interrupt Acknowledge"]
    #[inline(always)]
    pub fn mb2free(&mut self) -> Mb2freeW<'_, AicackSpec> {
        Mb2freeW::new(self, 2)
    }
    #[doc = "Bit 3 - Mailbox 2 Done Interrupt Acknowledge"]
    #[inline(always)]
    pub fn mb2done(&mut self) -> Mb2doneW<'_, AicackSpec> {
        Mb2doneW::new(self, 3)
    }
    #[doc = "Bit 4 - Mailbox Linkable Interrupt Acknowledge"]
    #[inline(always)]
    pub fn mblnkabl(&mut self) -> MblnkablW<'_, AicackSpec> {
        MblnkablW::new(self, 4)
    }
}
#[doc = "AIC Acknowledge Register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`aicack::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AicackSpec;
impl crate::RegisterSpec for AicackSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`aicack::W`](W) writer structure"]
impl crate::Writable for AicackSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AICACK to value 0"]
impl crate::Resettable for AicackSpec {}
