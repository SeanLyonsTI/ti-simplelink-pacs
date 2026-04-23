#[doc = "Register `BANK0INFO1` reader"]
pub type R = crate::R<Bank0info1Spec>;
#[doc = "Non-main region size in sectors Minimum: 0x0 (0) Maximum: 0x10 (16)\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Nonmainsize {
    #[doc = "32: Maximum value of NONMAINSIZE"]
    Maxsectors = 32,
    #[doc = "0: Minimum value of NONMAINSIZE"]
    Minsectors = 0,
}
impl From<Nonmainsize> for u8 {
    #[inline(always)]
    fn from(variant: Nonmainsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Nonmainsize {
    type Ux = u8;
}
impl crate::IsEnum for Nonmainsize {}
#[doc = "Field `NONMAINSIZE` reader - Non-main region size in sectors Minimum: 0x0 (0) Maximum: 0x10 (16)"]
pub type NonmainsizeR = crate::FieldReader<Nonmainsize>;
impl NonmainsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Nonmainsize> {
        match self.bits {
            32 => Some(Nonmainsize::Maxsectors),
            0 => Some(Nonmainsize::Minsectors),
            _ => None,
        }
    }
    #[doc = "Maximum value of NONMAINSIZE"]
    #[inline(always)]
    pub fn is_maxsectors(&self) -> bool {
        *self == Nonmainsize::Maxsectors
    }
    #[doc = "Minimum value of NONMAINSIZE"]
    #[inline(always)]
    pub fn is_minsectors(&self) -> bool {
        *self == Nonmainsize::Minsectors
    }
}
#[doc = "Trim region size in sectors Minimum: 0x0 (0) Maximum: 0x10 (16)\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trimsize {
    #[doc = "32: Maximum value of TRIMSIZE"]
    Maxsectors = 32,
    #[doc = "0: Minimum value of TRIMSIZE"]
    Minsectors = 0,
}
impl From<Trimsize> for u8 {
    #[inline(always)]
    fn from(variant: Trimsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trimsize {
    type Ux = u8;
}
impl crate::IsEnum for Trimsize {}
#[doc = "Field `TRIMSIZE` reader - Trim region size in sectors Minimum: 0x0 (0) Maximum: 0x10 (16)"]
pub type TrimsizeR = crate::FieldReader<Trimsize>;
impl TrimsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trimsize> {
        match self.bits {
            32 => Some(Trimsize::Maxsectors),
            0 => Some(Trimsize::Minsectors),
            _ => None,
        }
    }
    #[doc = "Maximum value of TRIMSIZE"]
    #[inline(always)]
    pub fn is_maxsectors(&self) -> bool {
        *self == Trimsize::Maxsectors
    }
    #[doc = "Minimum value of TRIMSIZE"]
    #[inline(always)]
    pub fn is_minsectors(&self) -> bool {
        *self == Trimsize::Minsectors
    }
}
#[doc = "Engr region size in sectors Minimum: 0x0 (0) Maximum: 0x10 (16)\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Engrsize {
    #[doc = "32: Maximum value of ENGRSIZE"]
    Maxsectors = 32,
    #[doc = "0: Minimum value of ENGRSIZE"]
    Minsectors = 0,
}
impl From<Engrsize> for u8 {
    #[inline(always)]
    fn from(variant: Engrsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Engrsize {
    type Ux = u8;
}
impl crate::IsEnum for Engrsize {}
#[doc = "Field `ENGRSIZE` reader - Engr region size in sectors Minimum: 0x0 (0) Maximum: 0x10 (16)"]
pub type EngrsizeR = crate::FieldReader<Engrsize>;
impl EngrsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Engrsize> {
        match self.bits {
            32 => Some(Engrsize::Maxsectors),
            0 => Some(Engrsize::Minsectors),
            _ => None,
        }
    }
    #[doc = "Maximum value of ENGRSIZE"]
    #[inline(always)]
    pub fn is_maxsectors(&self) -> bool {
        *self == Engrsize::Maxsectors
    }
    #[doc = "Minimum value of ENGRSIZE"]
    #[inline(always)]
    pub fn is_minsectors(&self) -> bool {
        *self == Engrsize::Minsectors
    }
}
impl R {
    #[doc = "Bits 0:7 - Non-main region size in sectors Minimum: 0x0 (0) Maximum: 0x10 (16)"]
    #[inline(always)]
    pub fn nonmainsize(&self) -> NonmainsizeR {
        NonmainsizeR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Trim region size in sectors Minimum: 0x0 (0) Maximum: 0x10 (16)"]
    #[inline(always)]
    pub fn trimsize(&self) -> TrimsizeR {
        TrimsizeR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Engr region size in sectors Minimum: 0x0 (0) Maximum: 0x10 (16)"]
    #[inline(always)]
    pub fn engrsize(&self) -> EngrsizeR {
        EngrsizeR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[doc = "Bank Info1 Register for bank 0. Read only register detailing information about Non-Main, Trim, and Engr region sizes in the bank.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`bank0info1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Bank0info1Spec;
impl crate::RegisterSpec for Bank0info1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bank0info1::R`](R) reader structure"]
impl crate::Readable for Bank0info1Spec {}
#[doc = "`reset()` method sets BANK0INFO1 to value 0x0001_0101"]
impl crate::Resettable for Bank0info1Spec {
    const RESET_VALUE: u32 = 0x0001_0101;
}
