#[doc = "Register `DESCEX` reader"]
pub type R = crate::R<DescexSpec>;
#[doc = "Number of DIOs supported. Total DIOs supported is NUMDIO value +1.\n\nValue on reset: 30"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Numdio {
    #[doc = "63: Highest possible value"]
    Maximum = 63,
    #[doc = "0: Smallest value"]
    Minimum = 0,
}
impl From<Numdio> for u8 {
    #[inline(always)]
    fn from(variant: Numdio) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Numdio {
    type Ux = u8;
}
impl crate::IsEnum for Numdio {}
#[doc = "Field `NUMDIO` reader - Number of DIOs supported. Total DIOs supported is NUMDIO value +1."]
pub type NumdioR = crate::FieldReader<Numdio>;
impl NumdioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Numdio> {
        match self.bits {
            63 => Some(Numdio::Maximum),
            0 => Some(Numdio::Minimum),
            _ => None,
        }
    }
    #[doc = "Highest possible value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Numdio::Maximum
    }
    #[doc = "Smallest value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Numdio::Minimum
    }
}
#[doc = "High drive IO supported by IOC.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hdio {
    #[doc = "1: HD IO supported by IOC"]
    Present = 1,
    #[doc = "0: HD IO not supported by IOC"]
    Absent = 0,
}
impl From<Hdio> for bool {
    #[inline(always)]
    fn from(variant: Hdio) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HDIO` reader - High drive IO supported by IOC."]
pub type HdioR = crate::BitReader<Hdio>;
impl HdioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hdio {
        match self.bits {
            true => Hdio::Present,
            false => Hdio::Absent,
        }
    }
    #[doc = "HD IO supported by IOC"]
    #[inline(always)]
    pub fn is_present(&self) -> bool {
        *self == Hdio::Present
    }
    #[doc = "HD IO not supported by IOC"]
    #[inline(always)]
    pub fn is_absent(&self) -> bool {
        *self == Hdio::Absent
    }
}
#[doc = "Number of high drive IOs supported. Total high drive IOs supported is NUMHDIO value +1.\n\nValue on reset: 5"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Numhdio {
    #[doc = "31: Highest possible value"]
    Maximum = 31,
    #[doc = "0: Smallest value"]
    Minimum = 0,
}
impl From<Numhdio> for u8 {
    #[inline(always)]
    fn from(variant: Numhdio) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Numhdio {
    type Ux = u8;
}
impl crate::IsEnum for Numhdio {}
#[doc = "Field `NUMHDIO` reader - Number of high drive IOs supported. Total high drive IOs supported is NUMHDIO value +1."]
pub type NumhdioR = crate::FieldReader<Numhdio>;
impl NumhdioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Numhdio> {
        match self.bits {
            31 => Some(Numhdio::Maximum),
            0 => Some(Numhdio::Minimum),
            _ => None,
        }
    }
    #[doc = "Highest possible value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Numhdio::Maximum
    }
    #[doc = "Smallest value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Numhdio::Minimum
    }
}
#[doc = "Number of DTB IOs supported. Total DTB IOs supported is NUMDTBIO value +1.\n\nValue on reset: 15"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Numdtbio {
    #[doc = "15: Highest possible value"]
    Maximum = 15,
    #[doc = "0: Smallest value"]
    Minimum = 0,
}
impl From<Numdtbio> for u8 {
    #[inline(always)]
    fn from(variant: Numdtbio) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Numdtbio {
    type Ux = u8;
}
impl crate::IsEnum for Numdtbio {}
#[doc = "Field `NUMDTBIO` reader - Number of DTB IOs supported. Total DTB IOs supported is NUMDTBIO value +1."]
pub type NumdtbioR = crate::FieldReader<Numdtbio>;
impl NumdtbioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Numdtbio> {
        match self.bits {
            15 => Some(Numdtbio::Maximum),
            0 => Some(Numdtbio::Minimum),
            _ => None,
        }
    }
    #[doc = "Highest possible value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Numdtbio::Maximum
    }
    #[doc = "Smallest value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Numdtbio::Minimum
    }
}
impl R {
    #[doc = "Bits 0:5 - Number of DIOs supported. Total DIOs supported is NUMDIO value +1."]
    #[inline(always)]
    pub fn numdio(&self) -> NumdioR {
        NumdioR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 6 - High drive IO supported by IOC."]
    #[inline(always)]
    pub fn hdio(&self) -> HdioR {
        HdioR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:11 - Number of high drive IOs supported. Total high drive IOs supported is NUMHDIO value +1."]
    #[inline(always)]
    pub fn numhdio(&self) -> NumhdioR {
        NumhdioR::new(((self.bits >> 7) & 0x1f) as u8)
    }
    #[doc = "Bits 12:15 - Number of DTB IOs supported. Total DTB IOs supported is NUMDTBIO value +1."]
    #[inline(always)]
    pub fn numdtbio(&self) -> NumdtbioR {
        NumdtbioR::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
#[doc = "Extended Description Register. This register provides configuration details of the IP to software drivers and end users.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescexSpec;
impl crate::RegisterSpec for DescexSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`descex::R`](R) reader structure"]
impl crate::Readable for DescexSpec {}
#[doc = "`reset()` method sets DESCEX to value 0xf2de"]
impl crate::Resettable for DescexSpec {
    const RESET_VALUE: u32 = 0xf2de;
}
