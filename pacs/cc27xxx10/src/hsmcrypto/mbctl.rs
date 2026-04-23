#[doc = "Register `MBCTL` writer"]
pub type W = crate::W<MbctlSpec>;
#[doc = "The Host linked to input mailbox 1 can set after placing a token into Input Mailbox 1\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1in {
    #[doc = "1: Set Input Mailbox full"]
    Full = 1,
}
impl From<Mb1in> for bool {
    #[inline(always)]
    fn from(variant: Mb1in) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1IN` writer - The Host linked to input mailbox 1 can set after placing a token into Input Mailbox 1"]
pub type Mb1inW<'a, REG> = crate::BitWriter<'a, REG, Mb1in>;
impl<'a, REG> Mb1inW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Input Mailbox full"]
    #[inline(always)]
    pub fn full(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1in::Full)
    }
}
#[doc = "The Host for whom the token is in Output Mailbox 1 can clear the status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1out {
    #[doc = "1: Set output mailbox empty"]
    Emty = 1,
}
impl From<Mb1out> for bool {
    #[inline(always)]
    fn from(variant: Mb1out) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1OUT` writer - The Host for whom the token is in Output Mailbox 1 can clear the status"]
pub type Mb1outW<'a, REG> = crate::BitWriter<'a, REG, Mb1out>;
impl<'a, REG> Mb1outW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set output mailbox empty"]
    #[inline(always)]
    pub fn emty(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1out::Emty)
    }
}
#[doc = "Link Mailbox to this Host. Host can link to a mailbox only if it is not filled and not linked to another host\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1lnk {
    #[doc = "1: Link Mailbox 1"]
    Lnk = 1,
}
impl From<Mb1lnk> for bool {
    #[inline(always)]
    fn from(variant: Mb1lnk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1LNK` writer - Link Mailbox to this Host. Host can link to a mailbox only if it is not filled and not linked to another host"]
pub type Mb1lnkW<'a, REG> = crate::BitWriter<'a, REG, Mb1lnk>;
impl<'a, REG> Mb1lnkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Link Mailbox 1"]
    #[inline(always)]
    pub fn lnk(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1lnk::Lnk)
    }
}
#[doc = "Unlink the Mailbox from this host\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1unlnk {
    #[doc = "1: Unlink Mailbox 1"]
    Unlnk = 1,
}
impl From<Mb1unlnk> for bool {
    #[inline(always)]
    fn from(variant: Mb1unlnk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1UNLNK` writer - Unlink the Mailbox from this host"]
pub type Mb1unlnkW<'a, REG> = crate::BitWriter<'a, REG, Mb1unlnk>;
impl<'a, REG> Mb1unlnkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Unlink Mailbox 1"]
    #[inline(always)]
    pub fn unlnk(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1unlnk::Unlnk)
    }
}
#[doc = "The Host linked to input mailbox 2 can set after placing a token into Input Mailbox 2\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2in {
    #[doc = "1: Set Input Mailbox full"]
    Full = 1,
}
impl From<Mb2in> for bool {
    #[inline(always)]
    fn from(variant: Mb2in) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2IN` writer - The Host linked to input mailbox 2 can set after placing a token into Input Mailbox 2"]
pub type Mb2inW<'a, REG> = crate::BitWriter<'a, REG, Mb2in>;
impl<'a, REG> Mb2inW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Input Mailbox full"]
    #[inline(always)]
    pub fn full(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2in::Full)
    }
}
#[doc = "The Host for whom the token is in Output Mailbox 1 can clear the status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2out {
    #[doc = "1: Set output mailbox empty"]
    Emty = 1,
}
impl From<Mb2out> for bool {
    #[inline(always)]
    fn from(variant: Mb2out) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2OUT` writer - The Host for whom the token is in Output Mailbox 1 can clear the status"]
pub type Mb2outW<'a, REG> = crate::BitWriter<'a, REG, Mb2out>;
impl<'a, REG> Mb2outW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set output mailbox empty"]
    #[inline(always)]
    pub fn emty(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2out::Emty)
    }
}
#[doc = "Link Mailbox to this Host. Host can link to a mailbox only if it is not filled and not linked to another host\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2lnk {
    #[doc = "1: Link Mailbox 2"]
    Lnk = 1,
}
impl From<Mb2lnk> for bool {
    #[inline(always)]
    fn from(variant: Mb2lnk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2LNK` writer - Link Mailbox to this Host. Host can link to a mailbox only if it is not filled and not linked to another host"]
pub type Mb2lnkW<'a, REG> = crate::BitWriter<'a, REG, Mb2lnk>;
impl<'a, REG> Mb2lnkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Link Mailbox 2"]
    #[inline(always)]
    pub fn lnk(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2lnk::Lnk)
    }
}
#[doc = "Unlink the Mailbox from this host\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2ulnk {
    #[doc = "1: unlink Mailbox 2"]
    Unlnk = 1,
}
impl From<Mb2ulnk> for bool {
    #[inline(always)]
    fn from(variant: Mb2ulnk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2ULNK` writer - Unlink the Mailbox from this host"]
pub type Mb2ulnkW<'a, REG> = crate::BitWriter<'a, REG, Mb2ulnk>;
impl<'a, REG> Mb2ulnkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "unlink Mailbox 2"]
    #[inline(always)]
    pub fn unlnk(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2ulnk::Unlnk)
    }
}
impl W {
    #[doc = "Bit 0 - The Host linked to input mailbox 1 can set after placing a token into Input Mailbox 1"]
    #[inline(always)]
    #[must_use]
    pub fn mb1in(&mut self) -> Mb1inW<MbctlSpec> {
        Mb1inW::new(self, 0)
    }
    #[doc = "Bit 1 - The Host for whom the token is in Output Mailbox 1 can clear the status"]
    #[inline(always)]
    #[must_use]
    pub fn mb1out(&mut self) -> Mb1outW<MbctlSpec> {
        Mb1outW::new(self, 1)
    }
    #[doc = "Bit 2 - Link Mailbox to this Host. Host can link to a mailbox only if it is not filled and not linked to another host"]
    #[inline(always)]
    #[must_use]
    pub fn mb1lnk(&mut self) -> Mb1lnkW<MbctlSpec> {
        Mb1lnkW::new(self, 2)
    }
    #[doc = "Bit 3 - Unlink the Mailbox from this host"]
    #[inline(always)]
    #[must_use]
    pub fn mb1unlnk(&mut self) -> Mb1unlnkW<MbctlSpec> {
        Mb1unlnkW::new(self, 3)
    }
    #[doc = "Bit 4 - The Host linked to input mailbox 2 can set after placing a token into Input Mailbox 2"]
    #[inline(always)]
    #[must_use]
    pub fn mb2in(&mut self) -> Mb2inW<MbctlSpec> {
        Mb2inW::new(self, 4)
    }
    #[doc = "Bit 5 - The Host for whom the token is in Output Mailbox 1 can clear the status"]
    #[inline(always)]
    #[must_use]
    pub fn mb2out(&mut self) -> Mb2outW<MbctlSpec> {
        Mb2outW::new(self, 5)
    }
    #[doc = "Bit 6 - Link Mailbox to this Host. Host can link to a mailbox only if it is not filled and not linked to another host"]
    #[inline(always)]
    #[must_use]
    pub fn mb2lnk(&mut self) -> Mb2lnkW<MbctlSpec> {
        Mb2lnkW::new(self, 6)
    }
    #[doc = "Bit 7 - Unlink the Mailbox from this host"]
    #[inline(always)]
    #[must_use]
    pub fn mb2ulnk(&mut self) -> Mb2ulnkW<MbctlSpec> {
        Mb2ulnkW::new(self, 7)
    }
}
#[doc = "Mailbox Control Register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mbctl::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MbctlSpec;
impl crate::RegisterSpec for MbctlSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`mbctl::W`](W) writer structure"]
impl crate::Writable for MbctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MBCTL to value 0"]
impl crate::Resettable for MbctlSpec {
    const RESET_VALUE: u32 = 0;
}
