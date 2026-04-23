#[doc = "Register `AICENSET` writer"]
pub type W = crate::W<AicensetSpec>;
#[doc = "MailBox 1 Free Interrupt Enable Set\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1free {
    #[doc = "1: Set Enable"]
    Set = 1,
}
impl From<Mb1free> for bool {
    #[inline(always)]
    fn from(variant: Mb1free) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1FREE` writer - MailBox 1 Free Interrupt Enable Set"]
pub type Mb1freeW<'a, REG> = crate::BitWriter<'a, REG, Mb1free>;
impl<'a, REG> Mb1freeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Enable"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1free::Set)
    }
}
#[doc = "MailBox 1 Token Done Interrupt Enable Set\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1done {
    #[doc = "1: Set Enable"]
    Set = 1,
}
impl From<Mb1done> for bool {
    #[inline(always)]
    fn from(variant: Mb1done) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1DONE` writer - MailBox 1 Token Done Interrupt Enable Set"]
pub type Mb1doneW<'a, REG> = crate::BitWriter<'a, REG, Mb1done>;
impl<'a, REG> Mb1doneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Enable"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1done::Set)
    }
}
#[doc = "MailBox 2 Free Interrupt Enable Set\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2free {
    #[doc = "1: Set Enable"]
    Set = 1,
}
impl From<Mb2free> for bool {
    #[inline(always)]
    fn from(variant: Mb2free) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2FREE` writer - MailBox 2 Free Interrupt Enable Set"]
pub type Mb2freeW<'a, REG> = crate::BitWriter<'a, REG, Mb2free>;
impl<'a, REG> Mb2freeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Enable"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2free::Set)
    }
}
#[doc = "MailBox 2 Token Done Interrupt Enable Set\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2done {
    #[doc = "1: Set Enable"]
    Set = 1,
}
impl From<Mb2done> for bool {
    #[inline(always)]
    fn from(variant: Mb2done) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2DONE` writer - MailBox 2 Token Done Interrupt Enable Set"]
pub type Mb2doneW<'a, REG> = crate::BitWriter<'a, REG, Mb2done>;
impl<'a, REG> Mb2doneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Enable"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2done::Set)
    }
}
#[doc = "Mailbox Linkable Interrupt Enable Set\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mblnkabl {
    #[doc = "1: Set Enable"]
    Set = 1,
}
impl From<Mblnkabl> for bool {
    #[inline(always)]
    fn from(variant: Mblnkabl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MBLNKABL` writer - Mailbox Linkable Interrupt Enable Set"]
pub type MblnkablW<'a, REG> = crate::BitWriter<'a, REG, Mblnkabl>;
impl<'a, REG> MblnkablW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Enable"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Mblnkabl::Set)
    }
}
impl W {
    #[doc = "Bit 0 - MailBox 1 Free Interrupt Enable Set"]
    #[inline(always)]
    #[must_use]
    pub fn mb1free(&mut self) -> Mb1freeW<AicensetSpec> {
        Mb1freeW::new(self, 0)
    }
    #[doc = "Bit 1 - MailBox 1 Token Done Interrupt Enable Set"]
    #[inline(always)]
    #[must_use]
    pub fn mb1done(&mut self) -> Mb1doneW<AicensetSpec> {
        Mb1doneW::new(self, 1)
    }
    #[doc = "Bit 2 - MailBox 2 Free Interrupt Enable Set"]
    #[inline(always)]
    #[must_use]
    pub fn mb2free(&mut self) -> Mb2freeW<AicensetSpec> {
        Mb2freeW::new(self, 2)
    }
    #[doc = "Bit 3 - MailBox 2 Token Done Interrupt Enable Set"]
    #[inline(always)]
    #[must_use]
    pub fn mb2done(&mut self) -> Mb2doneW<AicensetSpec> {
        Mb2doneW::new(self, 3)
    }
    #[doc = "Bit 4 - Mailbox Linkable Interrupt Enable Set"]
    #[inline(always)]
    #[must_use]
    pub fn mblnkabl(&mut self) -> MblnkablW<AicensetSpec> {
        MblnkablW::new(self, 4)
    }
}
#[doc = "AIC Enable Set Registers\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aicenset::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AicensetSpec;
impl crate::RegisterSpec for AicensetSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`aicenset::W`](W) writer structure"]
impl crate::Writable for AicensetSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets AICENSET to value 0"]
impl crate::Resettable for AicensetSpec {
    const RESET_VALUE: u32 = 0;
}
