#[doc = "Register `MBRST` writer"]
pub type W = crate::W<MbrstSpec>;
#[doc = "Set only - Master Host can clear mbx_out_full bit in MBSTA by writing 1b here.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1out {
    #[doc = "1: Set Mailbox Empty"]
    Emty = 1,
}
impl From<Mb1out> for bool {
    #[inline(always)]
    fn from(variant: Mb1out) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1OUT` writer - Set only - Master Host can clear mbx_out_full bit in MBSTA by writing 1b here."]
pub type Mb1outW<'a, REG> = crate::BitWriter<'a, REG, Mb1out>;
impl<'a, REG> Mb1outW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Mailbox Empty"]
    #[inline(always)]
    pub fn emty(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1out::Emty)
    }
}
#[doc = "Set only - Master Host can unlink mbx from current Host by writing 1b here.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1unlnk {
    #[doc = "1: Unlink Mailbox"]
    Unlnk = 1,
}
impl From<Mb1unlnk> for bool {
    #[inline(always)]
    fn from(variant: Mb1unlnk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1UNLNK` writer - Set only - Master Host can unlink mbx from current Host by writing 1b here."]
pub type Mb1unlnkW<'a, REG> = crate::BitWriter<'a, REG, Mb1unlnk>;
impl<'a, REG> Mb1unlnkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Unlink Mailbox"]
    #[inline(always)]
    pub fn unlnk(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1unlnk::Unlnk)
    }
}
#[doc = "Set only - Master Host can clear mbx_out_full bit in MBSTA by writing 1b here.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2out {
    #[doc = "1: Set Mailbox Empty"]
    Emty = 1,
}
impl From<Mb2out> for bool {
    #[inline(always)]
    fn from(variant: Mb2out) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2OUT` writer - Set only - Master Host can clear mbx_out_full bit in MBSTA by writing 1b here."]
pub type Mb2outW<'a, REG> = crate::BitWriter<'a, REG, Mb2out>;
impl<'a, REG> Mb2outW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Mailbox Empty"]
    #[inline(always)]
    pub fn emty(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2out::Emty)
    }
}
#[doc = "Set only - Master Host can unlink mbx from current Host by writing 1b here.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2ulnk {
    #[doc = "1: Unlink Mailbox"]
    Unlnk = 1,
}
impl From<Mb2ulnk> for bool {
    #[inline(always)]
    fn from(variant: Mb2ulnk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2ULNK` writer - Set only - Master Host can unlink mbx from current Host by writing 1b here."]
pub type Mb2ulnkW<'a, REG> = crate::BitWriter<'a, REG, Mb2ulnk>;
impl<'a, REG> Mb2ulnkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Unlink Mailbox"]
    #[inline(always)]
    pub fn unlnk(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2ulnk::Unlnk)
    }
}
impl W {
    #[doc = "Bit 1 - Set only - Master Host can clear mbx_out_full bit in MBSTA by writing 1b here."]
    #[inline(always)]
    #[must_use]
    pub fn mb1out(&mut self) -> Mb1outW<MbrstSpec> {
        Mb1outW::new(self, 1)
    }
    #[doc = "Bit 3 - Set only - Master Host can unlink mbx from current Host by writing 1b here."]
    #[inline(always)]
    #[must_use]
    pub fn mb1unlnk(&mut self) -> Mb1unlnkW<MbrstSpec> {
        Mb1unlnkW::new(self, 3)
    }
    #[doc = "Bit 5 - Set only - Master Host can clear mbx_out_full bit in MBSTA by writing 1b here."]
    #[inline(always)]
    #[must_use]
    pub fn mb2out(&mut self) -> Mb2outW<MbrstSpec> {
        Mb2outW::new(self, 5)
    }
    #[doc = "Bit 7 - Set only - Master Host can unlink mbx from current Host by writing 1b here."]
    #[inline(always)]
    #[must_use]
    pub fn mb2ulnk(&mut self) -> Mb2ulnkW<MbrstSpec> {
        Mb2ulnkW::new(self, 7)
    }
}
#[doc = "Mailbox Reset Register. Only Master Host can write into this register\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mbrst::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MbrstSpec;
impl crate::RegisterSpec for MbrstSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`mbrst::W`](W) writer structure"]
impl crate::Writable for MbrstSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MBRST to value 0"]
impl crate::Resettable for MbrstSpec {
    const RESET_VALUE: u32 = 0;
}
