#[doc = "Register `TRIS` reader"]
pub type R = crate::R<TrisSpec>;
#[doc = "Data raw interrupt status This bit is cleared by writing a 1 to TICR.DATAIC.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dataris {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Dataris> for bool {
    #[inline(always)]
    fn from(variant: Dataris) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DATARIS` reader - Data raw interrupt status This bit is cleared by writing a 1 to TICR.DATAIC."]
pub type DatarisR = crate::BitReader<Dataris>;
impl DatarisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dataris {
        match self.bits {
            true => Dataris::Set,
            false => Dataris::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Dataris::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Dataris::Clr
    }
}
#[doc = "Start condition raw interrupt status This bit is cleared by writing a 1 to TICR.STARTIC.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Startris {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Startris> for bool {
    #[inline(always)]
    fn from(variant: Startris) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STARTRIS` reader - Start condition raw interrupt status This bit is cleared by writing a 1 to TICR.STARTIC."]
pub type StartrisR = crate::BitReader<Startris>;
impl StartrisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Startris {
        match self.bits {
            true => Startris::Set,
            false => Startris::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Startris::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Startris::Clr
    }
}
#[doc = "Stop condition raw interrupt status This bit is cleared by writing a 1 to TICR.STOPIC.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopris {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Stopris> for bool {
    #[inline(always)]
    fn from(variant: Stopris) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STOPRIS` reader - Stop condition raw interrupt status This bit is cleared by writing a 1 to TICR.STOPIC."]
pub type StoprisR = crate::BitReader<Stopris>;
impl StoprisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stopris {
        match self.bits {
            true => Stopris::Set,
            false => Stopris::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Stopris::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Stopris::Clr
    }
}
impl R {
    #[doc = "Bit 0 - Data raw interrupt status This bit is cleared by writing a 1 to TICR.DATAIC."]
    #[inline(always)]
    pub fn dataris(&self) -> DatarisR {
        DatarisR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Start condition raw interrupt status This bit is cleared by writing a 1 to TICR.STARTIC."]
    #[inline(always)]
    pub fn startris(&self) -> StartrisR {
        StartrisR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Stop condition raw interrupt status This bit is cleared by writing a 1 to TICR.STOPIC."]
    #[inline(always)]
    pub fn stopris(&self) -> StoprisR {
        StoprisR::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "Target raw interrupt status This register shows the unmasked interrupt status.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tris::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TrisSpec;
impl crate::RegisterSpec for TrisSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tris::R`](R) reader structure"]
impl crate::Readable for TrisSpec {}
#[doc = "`reset()` method sets TRIS to value 0"]
impl crate::Resettable for TrisSpec {
    const RESET_VALUE: u32 = 0;
}
