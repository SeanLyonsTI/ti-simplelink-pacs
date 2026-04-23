#[doc = "Register `MBSTA` reader"]
pub type R = crate::R<MbstaSpec>;
#[doc = "Input Mailbox 1 Status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1in {
    #[doc = "1: Mailbox is Full"]
    Full = 1,
    #[doc = "0: Mailbox is Empty"]
    Emty = 0,
}
impl From<Mb1in> for bool {
    #[inline(always)]
    fn from(variant: Mb1in) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1IN` reader - Input Mailbox 1 Status"]
pub type Mb1inR = crate::BitReader<Mb1in>;
impl Mb1inR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb1in {
        match self.bits {
            true => Mb1in::Full,
            false => Mb1in::Emty,
        }
    }
    #[doc = "Mailbox is Full"]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == Mb1in::Full
    }
    #[doc = "Mailbox is Empty"]
    #[inline(always)]
    pub fn is_emty(&self) -> bool {
        *self == Mb1in::Emty
    }
}
#[doc = "Output Mailbox 1 Status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1out {
    #[doc = "1: Mailbox is Full"]
    Full = 1,
    #[doc = "0: Mailbox is Empty"]
    Emty = 0,
}
impl From<Mb1out> for bool {
    #[inline(always)]
    fn from(variant: Mb1out) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1OUT` reader - Output Mailbox 1 Status"]
pub type Mb1outR = crate::BitReader<Mb1out>;
impl Mb1outR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb1out {
        match self.bits {
            true => Mb1out::Full,
            false => Mb1out::Emty,
        }
    }
    #[doc = "Mailbox is Full"]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == Mb1out::Full
    }
    #[doc = "Mailbox is Empty"]
    #[inline(always)]
    pub fn is_emty(&self) -> bool {
        *self == Mb1out::Emty
    }
}
#[doc = "Mailbox 1 Link Status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1lnkd {
    #[doc = "1: This Host is linked to Mailbox"]
    Lnkd = 1,
    #[doc = "0: This Host is not linked to Mailbox"]
    Nlnkd = 0,
}
impl From<Mb1lnkd> for bool {
    #[inline(always)]
    fn from(variant: Mb1lnkd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1LNKD` reader - Mailbox 1 Link Status"]
pub type Mb1lnkdR = crate::BitReader<Mb1lnkd>;
impl Mb1lnkdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb1lnkd {
        match self.bits {
            true => Mb1lnkd::Lnkd,
            false => Mb1lnkd::Nlnkd,
        }
    }
    #[doc = "This Host is linked to Mailbox"]
    #[inline(always)]
    pub fn is_lnkd(&self) -> bool {
        *self == Mb1lnkd::Lnkd
    }
    #[doc = "This Host is not linked to Mailbox"]
    #[inline(always)]
    pub fn is_nlnkd(&self) -> bool {
        *self == Mb1lnkd::Nlnkd
    }
}
#[doc = "Input Mailbox 1 available status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb1avail {
    #[doc = "1: Input Mailbox is available for linking by this Host"]
    Avail = 1,
    #[doc = "0: Input Mailbox is linked to a Host or is filled"]
    Navail = 0,
}
impl From<Mb1avail> for bool {
    #[inline(always)]
    fn from(variant: Mb1avail) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB1AVAIL` reader - Input Mailbox 1 available status"]
pub type Mb1availR = crate::BitReader<Mb1avail>;
impl Mb1availR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb1avail {
        match self.bits {
            true => Mb1avail::Avail,
            false => Mb1avail::Navail,
        }
    }
    #[doc = "Input Mailbox is available for linking by this Host"]
    #[inline(always)]
    pub fn is_avail(&self) -> bool {
        *self == Mb1avail::Avail
    }
    #[doc = "Input Mailbox is linked to a Host or is filled"]
    #[inline(always)]
    pub fn is_navail(&self) -> bool {
        *self == Mb1avail::Navail
    }
}
#[doc = "Input Mailbox 2 Status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2in {
    #[doc = "1: Mailbox is Full"]
    Full = 1,
    #[doc = "0: Mailbox is Empty"]
    Emty = 0,
}
impl From<Mb2in> for bool {
    #[inline(always)]
    fn from(variant: Mb2in) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2IN` reader - Input Mailbox 2 Status"]
pub type Mb2inR = crate::BitReader<Mb2in>;
impl Mb2inR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb2in {
        match self.bits {
            true => Mb2in::Full,
            false => Mb2in::Emty,
        }
    }
    #[doc = "Mailbox is Full"]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == Mb2in::Full
    }
    #[doc = "Mailbox is Empty"]
    #[inline(always)]
    pub fn is_emty(&self) -> bool {
        *self == Mb2in::Emty
    }
}
#[doc = "Output Mailbox 2 Status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2out {
    #[doc = "1: Mailbox is Full"]
    Full = 1,
    #[doc = "0: Mailbox is Empty"]
    Emty = 0,
}
impl From<Mb2out> for bool {
    #[inline(always)]
    fn from(variant: Mb2out) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2OUT` reader - Output Mailbox 2 Status"]
pub type Mb2outR = crate::BitReader<Mb2out>;
impl Mb2outR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb2out {
        match self.bits {
            true => Mb2out::Full,
            false => Mb2out::Emty,
        }
    }
    #[doc = "Mailbox is Full"]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == Mb2out::Full
    }
    #[doc = "Mailbox is Empty"]
    #[inline(always)]
    pub fn is_emty(&self) -> bool {
        *self == Mb2out::Emty
    }
}
#[doc = "Mailbox 2 Link Status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2lnkd {
    #[doc = "1: This Host is linked to Mailbox"]
    Lnkd = 1,
    #[doc = "0: This Host is not linked to Mailbox"]
    Nlnkd = 0,
}
impl From<Mb2lnkd> for bool {
    #[inline(always)]
    fn from(variant: Mb2lnkd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2LNKD` reader - Mailbox 2 Link Status"]
pub type Mb2lnkdR = crate::BitReader<Mb2lnkd>;
impl Mb2lnkdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb2lnkd {
        match self.bits {
            true => Mb2lnkd::Lnkd,
            false => Mb2lnkd::Nlnkd,
        }
    }
    #[doc = "This Host is linked to Mailbox"]
    #[inline(always)]
    pub fn is_lnkd(&self) -> bool {
        *self == Mb2lnkd::Lnkd
    }
    #[doc = "This Host is not linked to Mailbox"]
    #[inline(always)]
    pub fn is_nlnkd(&self) -> bool {
        *self == Mb2lnkd::Nlnkd
    }
}
#[doc = "Input Mailbox 2 available status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mb2avail {
    #[doc = "1: Input Mailbox is available for linking by this Host"]
    Avail = 1,
    #[doc = "0: Input Mailbox is linked to a Host or is filled"]
    Navail = 0,
}
impl From<Mb2avail> for bool {
    #[inline(always)]
    fn from(variant: Mb2avail) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MB2AVAIL` reader - Input Mailbox 2 available status"]
pub type Mb2availR = crate::BitReader<Mb2avail>;
impl Mb2availR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mb2avail {
        match self.bits {
            true => Mb2avail::Avail,
            false => Mb2avail::Navail,
        }
    }
    #[doc = "Input Mailbox is available for linking by this Host"]
    #[inline(always)]
    pub fn is_avail(&self) -> bool {
        *self == Mb2avail::Avail
    }
    #[doc = "Input Mailbox is linked to a Host or is filled"]
    #[inline(always)]
    pub fn is_navail(&self) -> bool {
        *self == Mb2avail::Navail
    }
}
impl R {
    #[doc = "Bit 0 - Input Mailbox 1 Status"]
    #[inline(always)]
    pub fn mb1in(&self) -> Mb1inR {
        Mb1inR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Output Mailbox 1 Status"]
    #[inline(always)]
    pub fn mb1out(&self) -> Mb1outR {
        Mb1outR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Mailbox 1 Link Status"]
    #[inline(always)]
    pub fn mb1lnkd(&self) -> Mb1lnkdR {
        Mb1lnkdR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Input Mailbox 1 available status"]
    #[inline(always)]
    pub fn mb1avail(&self) -> Mb1availR {
        Mb1availR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Input Mailbox 2 Status"]
    #[inline(always)]
    pub fn mb2in(&self) -> Mb2inR {
        Mb2inR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Output Mailbox 2 Status"]
    #[inline(always)]
    pub fn mb2out(&self) -> Mb2outR {
        Mb2outR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Mailbox 2 Link Status"]
    #[inline(always)]
    pub fn mb2lnkd(&self) -> Mb2lnkdR {
        Mb2lnkdR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Input Mailbox 2 available status"]
    #[inline(always)]
    pub fn mb2avail(&self) -> Mb2availR {
        Mb2availR::new(((self.bits >> 7) & 1) != 0)
    }
}
#[doc = "Mailbox Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mbsta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MbstaSpec;
impl crate::RegisterSpec for MbstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mbsta::R`](R) reader structure"]
impl crate::Readable for MbstaSpec {}
#[doc = "`reset()` method sets MBSTA to value 0"]
impl crate::Resettable for MbstaSpec {
    const RESET_VALUE: u32 = 0;
}
