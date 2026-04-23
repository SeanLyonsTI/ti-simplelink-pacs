#[doc = "Register `FLBSTA` reader"]
pub type R = crate::R<FlbstaSpec>;
#[doc = "Flash 1T Ready. This bit indicates if flash is ready in 1T mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fl1trdy {
    #[doc = "1: Ready"]
    Rdy = 1,
    #[doc = "0: Not Ready"]
    Notrdy = 0,
}
impl From<Fl1trdy> for bool {
    #[inline(always)]
    fn from(variant: Fl1trdy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FL1TRDY` reader - Flash 1T Ready. This bit indicates if flash is ready in 1T mode."]
pub type Fl1trdyR = crate::BitReader<Fl1trdy>;
impl Fl1trdyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fl1trdy {
        match self.bits {
            true => Fl1trdy::Rdy,
            false => Fl1trdy::Notrdy,
        }
    }
    #[doc = "Ready"]
    #[inline(always)]
    pub fn is_rdy(&self) -> bool {
        *self == Fl1trdy::Rdy
    }
    #[doc = "Not Ready"]
    #[inline(always)]
    pub fn is_notrdy(&self) -> bool {
        *self == Fl1trdy::Notrdy
    }
}
#[doc = "Flash 2T Ready. This bit indicates if flash is ready in 2T mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fl2trdy {
    #[doc = "1: Ready"]
    Rdy = 1,
    #[doc = "0: Not Ready"]
    Notrdy = 0,
}
impl From<Fl2trdy> for bool {
    #[inline(always)]
    fn from(variant: Fl2trdy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FL2TRDY` reader - Flash 2T Ready. This bit indicates if flash is ready in 2T mode."]
pub type Fl2trdyR = crate::BitReader<Fl2trdy>;
impl Fl2trdyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fl2trdy {
        match self.bits {
            true => Fl2trdy::Rdy,
            false => Fl2trdy::Notrdy,
        }
    }
    #[doc = "Ready"]
    #[inline(always)]
    pub fn is_rdy(&self) -> bool {
        *self == Fl2trdy::Rdy
    }
    #[doc = "Not Ready"]
    #[inline(always)]
    pub fn is_notrdy(&self) -> bool {
        *self == Fl2trdy::Notrdy
    }
}
#[doc = "This bit indicates if flash is busy.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    #[doc = "1: Busy"]
    Busy = 1,
    #[doc = "0: Idle"]
    Idle = 0,
}
impl From<Busy> for bool {
    #[inline(always)]
    fn from(variant: Busy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSY` reader - This bit indicates if flash is busy."]
pub type BusyR = crate::BitReader<Busy>;
impl BusyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Busy {
        match self.bits {
            true => Busy::Busy,
            false => Busy::Idle,
        }
    }
    #[doc = "Busy"]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == Busy::Busy
    }
    #[doc = "Idle"]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == Busy::Idle
    }
}
#[doc = "Parity Error. This bit indicates parity error on write/erase $amp; read protection MMRs. This bit is sticky when set to 1 by hardware.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parerr {
    #[doc = "1: Error"]
    Err = 1,
    #[doc = "0: No Error"]
    Noerr = 0,
}
impl From<Parerr> for bool {
    #[inline(always)]
    fn from(variant: Parerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PARERR` reader - Parity Error. This bit indicates parity error on write/erase $amp; read protection MMRs. This bit is sticky when set to 1 by hardware."]
pub type ParerrR = crate::BitReader<Parerr>;
impl ParerrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Parerr {
        match self.bits {
            true => Parerr::Err,
            false => Parerr::Noerr,
        }
    }
    #[doc = "Error"]
    #[inline(always)]
    pub fn is_err(&self) -> bool {
        *self == Parerr::Err
    }
    #[doc = "No Error"]
    #[inline(always)]
    pub fn is_noerr(&self) -> bool {
        *self == Parerr::Noerr
    }
}
#[doc = "Bank 0 Busy. This bit indicates if flash Bank 0 is busy.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum B0bsy {
    #[doc = "1: Busy"]
    Busy = 1,
    #[doc = "0: Idle"]
    Idle = 0,
}
impl From<B0bsy> for bool {
    #[inline(always)]
    fn from(variant: B0bsy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `B0BSY` reader - Bank 0 Busy. This bit indicates if flash Bank 0 is busy."]
pub type B0bsyR = crate::BitReader<B0bsy>;
impl B0bsyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B0bsy {
        match self.bits {
            true => B0bsy::Busy,
            false => B0bsy::Idle,
        }
    }
    #[doc = "Busy"]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == B0bsy::Busy
    }
    #[doc = "Idle"]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == B0bsy::Idle
    }
}
#[doc = "Bank 1 Busy. This bit indicates if flash Bank 1 is busy.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum B1bsy {
    #[doc = "1: Busy"]
    Busy = 1,
    #[doc = "0: Idle"]
    Idle = 0,
}
impl From<B1bsy> for bool {
    #[inline(always)]
    fn from(variant: B1bsy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `B1BSY` reader - Bank 1 Busy. This bit indicates if flash Bank 1 is busy."]
pub type B1bsyR = crate::BitReader<B1bsy>;
impl B1bsyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B1bsy {
        match self.bits {
            true => B1bsy::Busy,
            false => B1bsy::Idle,
        }
    }
    #[doc = "Busy"]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == B1bsy::Busy
    }
    #[doc = "Idle"]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == B1bsy::Idle
    }
}
impl R {
    #[doc = "Bit 0 - Flash 1T Ready. This bit indicates if flash is ready in 1T mode."]
    #[inline(always)]
    pub fn fl1trdy(&self) -> Fl1trdyR {
        Fl1trdyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Flash 2T Ready. This bit indicates if flash is ready in 2T mode."]
    #[inline(always)]
    pub fn fl2trdy(&self) -> Fl2trdyR {
        Fl2trdyR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This bit indicates if flash is busy."]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Parity Error. This bit indicates parity error on write/erase $amp; read protection MMRs. This bit is sticky when set to 1 by hardware."]
    #[inline(always)]
    pub fn parerr(&self) -> ParerrR {
        ParerrR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Bank 0 Busy. This bit indicates if flash Bank 0 is busy."]
    #[inline(always)]
    pub fn b0bsy(&self) -> B0bsyR {
        B0bsyR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Bank 1 Busy. This bit indicates if flash Bank 1 is busy."]
    #[inline(always)]
    pub fn b1bsy(&self) -> B1bsyR {
        B1bsyR::new(((self.bits >> 5) & 1) != 0)
    }
}
#[doc = "Flash Status. This register is used to indicate status of flash.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flbsta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlbstaSpec;
impl crate::RegisterSpec for FlbstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flbsta::R`](R) reader structure"]
impl crate::Readable for FlbstaSpec {}
#[doc = "`reset()` method sets FLBSTA to value 0"]
impl crate::Resettable for FlbstaSpec {
    const RESET_VALUE: u32 = 0;
}
