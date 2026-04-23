#[doc = "Register `QDECSTAT` reader"]
pub type R = crate::R<QdecstatSpec>;
#[doc = "Direction of count during QDEC mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qdir {
    #[doc = "1: Down (PHB leads PHA)"]
    Down = 1,
    #[doc = "0: Up (PHA leads PHB)"]
    Up = 0,
}
impl From<Qdir> for bool {
    #[inline(always)]
    fn from(variant: Qdir) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `QDIR` reader - Direction of count during QDEC mode."]
pub type QdirR = crate::BitReader<Qdir>;
impl QdirR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Qdir {
        match self.bits {
            true => Qdir::Down,
            false => Qdir::Up,
        }
    }
    #[doc = "Down (PHB leads PHA)"]
    #[inline(always)]
    pub fn is_down(&self) -> bool {
        *self == Qdir::Down
    }
    #[doc = "Up (PHA leads PHB)"]
    #[inline(always)]
    pub fn is_up(&self) -> bool {
        *self == Qdir::Up
    }
}
#[doc = "Double transition\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dbltrans {
    #[doc = "1: Double transition on phase inputs."]
    Dbl = 1,
    #[doc = "0: Single or no transition on phase inputs."]
    None = 0,
}
impl From<Dbltrans> for bool {
    #[inline(always)]
    fn from(variant: Dbltrans) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DBLTRANS` reader - Double transition"]
pub type DbltransR = crate::BitReader<Dbltrans>;
impl DbltransR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dbltrans {
        match self.bits {
            true => Dbltrans::Dbl,
            false => Dbltrans::None,
        }
    }
    #[doc = "Double transition on phase inputs."]
    #[inline(always)]
    pub fn is_dbl(&self) -> bool {
        *self == Dbltrans::Dbl
    }
    #[doc = "Single or no transition on phase inputs."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Dbltrans::None
    }
}
impl R {
    #[doc = "Bit 0 - Direction of count during QDEC mode."]
    #[inline(always)]
    pub fn qdir(&self) -> QdirR {
        QdirR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Double transition"]
    #[inline(always)]
    pub fn dbltrans(&self) -> DbltransR {
        DbltransR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "Quadrature Decoder Status This register can be used during QDEC mode to check the status of the quadrature decoder.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`qdecstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QdecstatSpec;
impl crate::RegisterSpec for QdecstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qdecstat::R`](R) reader structure"]
impl crate::Readable for QdecstatSpec {}
#[doc = "`reset()` method sets QDECSTAT to value 0"]
impl crate::Resettable for QdecstatSpec {
    const RESET_VALUE: u32 = 0;
}
