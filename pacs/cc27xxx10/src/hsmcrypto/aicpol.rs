#[doc = "Register `AICPOL` reader"]
pub type R = crate::R<AicpolSpec>;
#[doc = "Register `AICPOL` writer"]
pub type W = crate::W<AicpolSpec>;
#[doc = "Mailbox 1 Free Interrupt Polarity\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1free {
    #[doc = "1: High level/rising edge"]
    Highrise = 1,
    #[doc = "0: Low level/falling edge"]
    Lowfall = 0,
}
impl From<Mb1free> for bool {
    #[inline(always)]
    fn from(variant: Mb1free) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1FREE` reader - Mailbox 1 Free Interrupt Polarity"]
pub type Mb1freeR = crate::BitReader<Mb1free>;
impl Mb1freeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb1free {
        match self.bits {
            true => Mb1free::Highrise,
            false => Mb1free::Lowfall,
        }
    }
    #[doc = "High level/rising edge"]
    #[inline(always)]
    pub fn is_highrise(&self) -> bool {
        *self == Mb1free::Highrise
    }
    #[doc = "Low level/falling edge"]
    #[inline(always)]
    pub fn is_lowfall(&self) -> bool {
        *self == Mb1free::Lowfall
    }
}
#[doc = "Field `MB1FREE` writer - Mailbox 1 Free Interrupt Polarity"]
pub type Mb1freeW<'a, REG> = crate::BitWriter<'a, REG, Mb1free>;
impl<'a, REG> Mb1freeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "High level/rising edge"]
    #[inline(always)]
    pub fn highrise(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1free::Highrise)
    }
    #[doc = "Low level/falling edge"]
    #[inline(always)]
    pub fn lowfall(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1free::Lowfall)
    }
}
#[doc = "Mailbox 1 Token done Interrupt Polarity\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1done {
    #[doc = "1: High level/rising edge"]
    Highrise = 1,
    #[doc = "0: Low level/falling edge"]
    Lowfall = 0,
}
impl From<Mb1done> for bool {
    #[inline(always)]
    fn from(variant: Mb1done) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1DONE` reader - Mailbox 1 Token done Interrupt Polarity"]
pub type Mb1doneR = crate::BitReader<Mb1done>;
impl Mb1doneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb1done {
        match self.bits {
            true => Mb1done::Highrise,
            false => Mb1done::Lowfall,
        }
    }
    #[doc = "High level/rising edge"]
    #[inline(always)]
    pub fn is_highrise(&self) -> bool {
        *self == Mb1done::Highrise
    }
    #[doc = "Low level/falling edge"]
    #[inline(always)]
    pub fn is_lowfall(&self) -> bool {
        *self == Mb1done::Lowfall
    }
}
#[doc = "Field `MB1DONE` writer - Mailbox 1 Token done Interrupt Polarity"]
pub type Mb1doneW<'a, REG> = crate::BitWriter<'a, REG, Mb1done>;
impl<'a, REG> Mb1doneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "High level/rising edge"]
    #[inline(always)]
    pub fn highrise(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1done::Highrise)
    }
    #[doc = "Low level/falling edge"]
    #[inline(always)]
    pub fn lowfall(self) -> &'a mut crate::W<REG> {
        self.variant(Mb1done::Lowfall)
    }
}
#[doc = "Mailbox 2 Free Interrupt Polarity\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2free {
    #[doc = "1: High level/rising edge"]
    Highrise = 1,
    #[doc = "0: Low level/falling edge"]
    Lowfall = 0,
}
impl From<Mb2free> for bool {
    #[inline(always)]
    fn from(variant: Mb2free) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2FREE` reader - Mailbox 2 Free Interrupt Polarity"]
pub type Mb2freeR = crate::BitReader<Mb2free>;
impl Mb2freeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb2free {
        match self.bits {
            true => Mb2free::Highrise,
            false => Mb2free::Lowfall,
        }
    }
    #[doc = "High level/rising edge"]
    #[inline(always)]
    pub fn is_highrise(&self) -> bool {
        *self == Mb2free::Highrise
    }
    #[doc = "Low level/falling edge"]
    #[inline(always)]
    pub fn is_lowfall(&self) -> bool {
        *self == Mb2free::Lowfall
    }
}
#[doc = "Field `MB2FREE` writer - Mailbox 2 Free Interrupt Polarity"]
pub type Mb2freeW<'a, REG> = crate::BitWriter<'a, REG, Mb2free>;
impl<'a, REG> Mb2freeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "High level/rising edge"]
    #[inline(always)]
    pub fn highrise(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2free::Highrise)
    }
    #[doc = "Low level/falling edge"]
    #[inline(always)]
    pub fn lowfall(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2free::Lowfall)
    }
}
#[doc = "Mailbox 2 Token Done Interrupt Polarity\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2done {
    #[doc = "1: High level/rising edge"]
    Highrise = 1,
    #[doc = "0: Low level/falling edge"]
    Lowfall = 0,
}
impl From<Mb2done> for bool {
    #[inline(always)]
    fn from(variant: Mb2done) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2DONE` reader - Mailbox 2 Token Done Interrupt Polarity"]
pub type Mb2doneR = crate::BitReader<Mb2done>;
impl Mb2doneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb2done {
        match self.bits {
            true => Mb2done::Highrise,
            false => Mb2done::Lowfall,
        }
    }
    #[doc = "High level/rising edge"]
    #[inline(always)]
    pub fn is_highrise(&self) -> bool {
        *self == Mb2done::Highrise
    }
    #[doc = "Low level/falling edge"]
    #[inline(always)]
    pub fn is_lowfall(&self) -> bool {
        *self == Mb2done::Lowfall
    }
}
#[doc = "Field `MB2DONE` writer - Mailbox 2 Token Done Interrupt Polarity"]
pub type Mb2doneW<'a, REG> = crate::BitWriter<'a, REG, Mb2done>;
impl<'a, REG> Mb2doneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "High level/rising edge"]
    #[inline(always)]
    pub fn highrise(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2done::Highrise)
    }
    #[doc = "Low level/falling edge"]
    #[inline(always)]
    pub fn lowfall(self) -> &'a mut crate::W<REG> {
        self.variant(Mb2done::Lowfall)
    }
}
#[doc = "Mailbox Linkable Interrupt Polarity\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mblnkabl {
    #[doc = "1: High level/rising edge"]
    Highrise = 1,
    #[doc = "0: Low level/falling edge"]
    Lowfall = 0,
}
impl From<Mblnkabl> for bool {
    #[inline(always)]
    fn from(variant: Mblnkabl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MBLNKABL` reader - Mailbox Linkable Interrupt Polarity"]
pub type MblnkablR = crate::BitReader<Mblnkabl>;
impl MblnkablR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mblnkabl {
        match self.bits {
            true => Mblnkabl::Highrise,
            false => Mblnkabl::Lowfall,
        }
    }
    #[doc = "High level/rising edge"]
    #[inline(always)]
    pub fn is_highrise(&self) -> bool {
        *self == Mblnkabl::Highrise
    }
    #[doc = "Low level/falling edge"]
    #[inline(always)]
    pub fn is_lowfall(&self) -> bool {
        *self == Mblnkabl::Lowfall
    }
}
#[doc = "Field `MBLNKABL` writer - Mailbox Linkable Interrupt Polarity"]
pub type MblnkablW<'a, REG> = crate::BitWriter<'a, REG, Mblnkabl>;
impl<'a, REG> MblnkablW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "High level/rising edge"]
    #[inline(always)]
    pub fn highrise(self) -> &'a mut crate::W<REG> {
        self.variant(Mblnkabl::Highrise)
    }
    #[doc = "Low level/falling edge"]
    #[inline(always)]
    pub fn lowfall(self) -> &'a mut crate::W<REG> {
        self.variant(Mblnkabl::Lowfall)
    }
}
impl R {
    #[doc = "Bit 0 - Mailbox 1 Free Interrupt Polarity"]
    #[inline(always)]
    pub fn mb1free(&self) -> Mb1freeR {
        Mb1freeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Mailbox 1 Token done Interrupt Polarity"]
    #[inline(always)]
    pub fn mb1done(&self) -> Mb1doneR {
        Mb1doneR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Mailbox 2 Free Interrupt Polarity"]
    #[inline(always)]
    pub fn mb2free(&self) -> Mb2freeR {
        Mb2freeR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Mailbox 2 Token Done Interrupt Polarity"]
    #[inline(always)]
    pub fn mb2done(&self) -> Mb2doneR {
        Mb2doneR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Mailbox Linkable Interrupt Polarity"]
    #[inline(always)]
    pub fn mblnkabl(&self) -> MblnkablR {
        MblnkablR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Mailbox 1 Free Interrupt Polarity"]
    #[inline(always)]
    #[must_use]
    pub fn mb1free(&mut self) -> Mb1freeW<AicpolSpec> {
        Mb1freeW::new(self, 0)
    }
    #[doc = "Bit 1 - Mailbox 1 Token done Interrupt Polarity"]
    #[inline(always)]
    #[must_use]
    pub fn mb1done(&mut self) -> Mb1doneW<AicpolSpec> {
        Mb1doneW::new(self, 1)
    }
    #[doc = "Bit 2 - Mailbox 2 Free Interrupt Polarity"]
    #[inline(always)]
    #[must_use]
    pub fn mb2free(&mut self) -> Mb2freeW<AicpolSpec> {
        Mb2freeW::new(self, 2)
    }
    #[doc = "Bit 3 - Mailbox 2 Token Done Interrupt Polarity"]
    #[inline(always)]
    #[must_use]
    pub fn mb2done(&mut self) -> Mb2doneW<AicpolSpec> {
        Mb2doneW::new(self, 3)
    }
    #[doc = "Bit 4 - Mailbox Linkable Interrupt Polarity"]
    #[inline(always)]
    #[must_use]
    pub fn mblnkabl(&mut self) -> MblnkablW<AicpolSpec> {
        MblnkablW::new(self, 4)
    }
}
#[doc = "AIC Polarity Control Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aicpol::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aicpol::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AicpolSpec;
impl crate::RegisterSpec for AicpolSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aicpol::R`](R) reader structure"]
impl crate::Readable for AicpolSpec {}
#[doc = "`write(|w| ..)` method takes [`aicpol::W`](W) writer structure"]
impl crate::Writable for AicpolSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets AICPOL to value 0"]
impl crate::Resettable for AicpolSpec {
    const RESET_VALUE: u32 = 0;
}
