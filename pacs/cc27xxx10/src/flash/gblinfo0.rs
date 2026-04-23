#[doc = "Register `GBLINFO0` reader"]
pub type R = crate::R<Gblinfo0Spec>;
#[doc = "Sector size in bytes\n\nValue on reset: 2048"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Sectorsize {
    #[doc = "2048: Sector size is TWOKB"]
    Twokb = 2048,
    #[doc = "1024: Sector size is ONEKB"]
    Onekb = 1024,
}
impl From<Sectorsize> for u16 {
    #[inline(always)]
    fn from(variant: Sectorsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sectorsize {
    type Ux = u16;
}
impl crate::IsEnum for Sectorsize {}
#[doc = "Field `SECTORSIZE` reader - Sector size in bytes"]
pub type SectorsizeR = crate::FieldReader<Sectorsize>;
impl SectorsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sectorsize> {
        match self.bits {
            2048 => Some(Sectorsize::Twokb),
            1024 => Some(Sectorsize::Onekb),
            _ => None,
        }
    }
    #[doc = "Sector size is TWOKB"]
    #[inline(always)]
    pub fn is_twokb(&self) -> bool {
        *self == Sectorsize::Twokb
    }
    #[doc = "Sector size is ONEKB"]
    #[inline(always)]
    pub fn is_onekb(&self) -> bool {
        *self == Sectorsize::Onekb
    }
}
#[doc = "Number of banks instantiated Minimum: 1 Maximum: 5\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Numbanks {
    #[doc = "5: Maximum value"]
    Maximum = 5,
    #[doc = "1: Minimum value"]
    Minimum = 1,
}
impl From<Numbanks> for u8 {
    #[inline(always)]
    fn from(variant: Numbanks) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Numbanks {
    type Ux = u8;
}
impl crate::IsEnum for Numbanks {}
#[doc = "Field `NUMBANKS` reader - Number of banks instantiated Minimum: 1 Maximum: 5"]
pub type NumbanksR = crate::FieldReader<Numbanks>;
impl NumbanksR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Numbanks> {
        match self.bits {
            5 => Some(Numbanks::Maximum),
            1 => Some(Numbanks::Minimum),
            _ => None,
        }
    }
    #[doc = "Maximum value"]
    #[inline(always)]
    pub fn is_maximum(&self) -> bool {
        *self == Numbanks::Maximum
    }
    #[doc = "Minimum value"]
    #[inline(always)]
    pub fn is_minimum(&self) -> bool {
        *self == Numbanks::Minimum
    }
}
impl R {
    #[doc = "Bits 0:15 - Sector size in bytes"]
    #[inline(always)]
    pub fn sectorsize(&self) -> SectorsizeR {
        SectorsizeR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:18 - Number of banks instantiated Minimum: 1 Maximum: 5"]
    #[inline(always)]
    pub fn numbanks(&self) -> NumbanksR {
        NumbanksR::new(((self.bits >> 16) & 7) as u8)
    }
}
#[doc = "Global Info 0 Register Read only register detailing information about sector size and number of banks present.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gblinfo0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gblinfo0Spec;
impl crate::RegisterSpec for Gblinfo0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gblinfo0::R`](R) reader structure"]
impl crate::Readable for Gblinfo0Spec {}
#[doc = "`reset()` method sets GBLINFO0 to value 0x0002_0800"]
impl crate::Resettable for Gblinfo0Spec {
    const RESET_VALUE: u32 = 0x0002_0800;
}
