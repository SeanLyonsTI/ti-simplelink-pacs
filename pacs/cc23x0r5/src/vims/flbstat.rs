#[doc = "Register `FLBSTAT` reader"]
pub type R = crate::R<FlbstatSpec>;
#[doc = "This bit indicates if flash is ready in 1T mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum B1trdy {
    #[doc = "1: Ready"]
    Ready = 1,
    #[doc = "0: Not Ready"]
    Notready = 0,
}
impl From<B1trdy> for bool {
    #[inline(always)]
    fn from(variant: B1trdy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `B1TRDY` reader - This bit indicates if flash is ready in 1T mode."]
pub type B1trdyR = crate::BitReader<B1trdy>;
impl B1trdyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B1trdy {
        match self.bits {
            true => B1trdy::Ready,
            false => B1trdy::Notready,
        }
    }
    #[doc = "Ready"]
    #[inline(always)]
    pub fn is_ready(&self) -> bool {
        *self == B1trdy::Ready
    }
    #[doc = "Not Ready"]
    #[inline(always)]
    pub fn is_notready(&self) -> bool {
        *self == B1trdy::Notready
    }
}
#[doc = "This bit indicates if flash is ready in 2T mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum B2trdy {
    #[doc = "1: Ready"]
    Ready = 1,
    #[doc = "0: Not Ready"]
    Notready = 0,
}
impl From<B2trdy> for bool {
    #[inline(always)]
    fn from(variant: B2trdy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `B2TRDY` reader - This bit indicates if flash is ready in 2T mode."]
pub type B2trdyR = crate::BitReader<B2trdy>;
impl B2trdyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B2trdy {
        match self.bits {
            true => B2trdy::Ready,
            false => B2trdy::Notready,
        }
    }
    #[doc = "Ready"]
    #[inline(always)]
    pub fn is_ready(&self) -> bool {
        *self == B2trdy::Ready
    }
    #[doc = "Not Ready"]
    #[inline(always)]
    pub fn is_notready(&self) -> bool {
        *self == B2trdy::Notready
    }
}
#[doc = "This bit indicates if flash is busy.\n\nValue on reset: 0"]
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
#[doc = "Field `B0BSY` reader - This bit indicates if flash is busy."]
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
#[doc = "This bit indicates parity error on write/erase and read protection MMRs. This bit is sticky when set to 1 by hardware.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parerr {
    #[doc = "1: Error"]
    Error = 1,
    #[doc = "0: No Error"]
    Noerror = 0,
}
impl From<Parerr> for bool {
    #[inline(always)]
    fn from(variant: Parerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PARERR` reader - This bit indicates parity error on write/erase and read protection MMRs. This bit is sticky when set to 1 by hardware."]
pub type ParerrR = crate::BitReader<Parerr>;
impl ParerrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Parerr {
        match self.bits {
            true => Parerr::Error,
            false => Parerr::Noerror,
        }
    }
    #[doc = "Error"]
    #[inline(always)]
    pub fn is_error(&self) -> bool {
        *self == Parerr::Error
    }
    #[doc = "No Error"]
    #[inline(always)]
    pub fn is_noerror(&self) -> bool {
        *self == Parerr::Noerror
    }
}
impl R {
    #[doc = "Bit 0 - This bit indicates if flash is ready in 1T mode."]
    #[inline(always)]
    pub fn b1trdy(&self) -> B1trdyR {
        B1trdyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - This bit indicates if flash is ready in 2T mode."]
    #[inline(always)]
    pub fn b2trdy(&self) -> B2trdyR {
        B2trdyR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This bit indicates if flash is busy."]
    #[inline(always)]
    pub fn b0bsy(&self) -> B0bsyR {
        B0bsyR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - This bit indicates parity error on write/erase and read protection MMRs. This bit is sticky when set to 1 by hardware."]
    #[inline(always)]
    pub fn parerr(&self) -> ParerrR {
        ParerrR::new(((self.bits >> 3) & 1) != 0)
    }
}
#[doc = "This register is used to indicate status of flash. This register is not retained.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`flbstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlbstatSpec;
impl crate::RegisterSpec for FlbstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flbstat::R`](R) reader structure"]
impl crate::Readable for FlbstatSpec {}
#[doc = "`reset()` method sets FLBSTAT to value 0"]
impl crate::Resettable for FlbstatSpec {
    const RESET_VALUE: u32 = 0;
}
