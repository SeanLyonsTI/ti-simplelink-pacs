#[doc = "Register `TMIS` reader"]
pub type R = crate::R<TmisSpec>;
#[doc = "Start condition masked interrupt status This bit is cleared by writing a 1 to TICR.DATAIC.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Datamis {
    #[doc = "1: Masked interrupt occured"]
    Set = 1,
    #[doc = "0: Masked interrupt did not occur"]
    Clr = 0,
}
impl From<Datamis> for bool {
    #[inline(always)]
    fn from(variant: Datamis) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DATAMIS` reader - Start condition masked interrupt status This bit is cleared by writing a 1 to TICR.DATAIC."]
pub type DatamisR = crate::BitReader<Datamis>;
impl DatamisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Datamis {
        match self.bits {
            true => Datamis::Set,
            false => Datamis::Clr,
        }
    }
    #[doc = "Masked interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Datamis::Set
    }
    #[doc = "Masked interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Datamis::Clr
    }
}
#[doc = "Start condition masked interrupt status This bit is cleared by writing a 1 to TICR.STARTIC.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Startmis {
    #[doc = "1: Masked interrput occured"]
    Set = 1,
    #[doc = "0: Masked interrupt did not occur"]
    Clr = 0,
}
impl From<Startmis> for bool {
    #[inline(always)]
    fn from(variant: Startmis) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STARTMIS` reader - Start condition masked interrupt status This bit is cleared by writing a 1 to TICR.STARTIC."]
pub type StartmisR = crate::BitReader<Startmis>;
impl StartmisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Startmis {
        match self.bits {
            true => Startmis::Set,
            false => Startmis::Clr,
        }
    }
    #[doc = "Masked interrput occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Startmis::Set
    }
    #[doc = "Masked interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Startmis::Clr
    }
}
#[doc = "Stop condition masked interrupt status This bit is cleared by writing a 1 to TICR.STOPIC.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopmis {
    #[doc = "1: Masked interrupt occured"]
    Set = 1,
    #[doc = "0: Masked interrupt did not occur"]
    Clr = 0,
}
impl From<Stopmis> for bool {
    #[inline(always)]
    fn from(variant: Stopmis) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STOPMIS` reader - Stop condition masked interrupt status This bit is cleared by writing a 1 to TICR.STOPIC."]
pub type StopmisR = crate::BitReader<Stopmis>;
impl StopmisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Stopmis {
        match self.bits {
            true => Stopmis::Set,
            false => Stopmis::Clr,
        }
    }
    #[doc = "Masked interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Stopmis::Set
    }
    #[doc = "Masked interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Stopmis::Clr
    }
}
impl R {
    #[doc = "Bit 0 - Start condition masked interrupt status This bit is cleared by writing a 1 to TICR.DATAIC."]
    #[inline(always)]
    pub fn datamis(&self) -> DatamisR {
        DatamisR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Start condition masked interrupt status This bit is cleared by writing a 1 to TICR.STARTIC."]
    #[inline(always)]
    pub fn startmis(&self) -> StartmisR {
        StartmisR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Stop condition masked interrupt status This bit is cleared by writing a 1 to TICR.STOPIC."]
    #[inline(always)]
    pub fn stopmis(&self) -> StopmisR {
        StopmisR::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "Target Masked Interrupt Status This register shows which interrupt is active (based on result from TRIS and TIMR registers).\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tmis::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TmisSpec;
impl crate::RegisterSpec for TmisSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tmis::R`](R) reader structure"]
impl crate::Readable for TmisSpec {}
#[doc = "`reset()` method sets TMIS to value 0"]
impl crate::Resettable for TmisSpec {
    const RESET_VALUE: u32 = 0;
}
