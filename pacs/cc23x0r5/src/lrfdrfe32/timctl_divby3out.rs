#[doc = "Register `TIMCTL_DIVBY3OUT` reader"]
pub type R = crate::R<TimctlDivby3outSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Div3 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Div3> for u8 {
    #[inline(always)]
    fn from(variant: Div3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Div3 {
    type Ux = u8;
}
impl crate::IsEnum for Div3 {}
#[doc = "Field `DIV3` reader - Internal. Only to be used through TI provided API."]
pub type Div3R = crate::FieldReader<Div3>;
impl Div3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Div3> {
        match self.bits {
            15 => Some(Div3::Allones),
            0 => Some(Div3::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Div3::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Div3::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Timctl> for bool {
    #[inline(always)]
    fn from(variant: Timctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMCTL` reader - Internal. Only to be used through TI provided API."]
pub type TimctlR = crate::BitReader<Timctl>;
impl TimctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timctl {
        match self.bits {
            true => Timctl::En,
            false => Timctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Timctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Timctl::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Timsrc {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fref = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Magn1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Magn0 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Clk = 0,
}
impl From<Timsrc> for u8 {
    #[inline(always)]
    fn from(variant: Timsrc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Timsrc {
    type Ux = u8;
}
impl crate::IsEnum for Timsrc {}
#[doc = "Field `TIMSRC` reader - Internal. Only to be used through TI provided API."]
pub type TimsrcR = crate::FieldReader<Timsrc>;
impl TimsrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timsrc {
        match self.bits {
            3 => Timsrc::Fref,
            2 => Timsrc::Magn1,
            1 => Timsrc::Magn0,
            0 => Timsrc::Clk,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fref(&self) -> bool {
        *self == Timsrc::Fref
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_magn1(&self) -> bool {
        *self == Timsrc::Magn1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_magn0(&self) -> bool {
        *self == Timsrc::Magn0
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk(&self) -> bool {
        *self == Timsrc::Clk
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cntrctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Cntrctl> for bool {
    #[inline(always)]
    fn from(variant: Cntrctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CNTRCTL` reader - Internal. Only to be used through TI provided API."]
pub type CntrctlR = crate::BitReader<Cntrctl>;
impl CntrctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cntrctl {
        match self.bits {
            true => Cntrctl::En,
            false => Cntrctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cntrctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cntrctl::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cntrclr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Cntrclr> for bool {
    #[inline(always)]
    fn from(variant: Cntrclr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CNTRCLR` reader - Internal. Only to be used through TI provided API."]
pub type CntrclrR = crate::BitReader<Cntrclr>;
impl CntrclrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cntrclr {
        match self.bits {
            true => Cntrclr::One,
            false => Cntrclr::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Cntrclr::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Cntrclr::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cntrsrc {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fref = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Magn1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Magn0 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Clk = 0,
}
impl From<Cntrsrc> for u8 {
    #[inline(always)]
    fn from(variant: Cntrsrc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cntrsrc {
    type Ux = u8;
}
impl crate::IsEnum for Cntrsrc {}
#[doc = "Field `CNTRSRC` reader - Internal. Only to be used through TI provided API."]
pub type CntrsrcR = crate::FieldReader<Cntrsrc>;
impl CntrsrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cntrsrc {
        match self.bits {
            3 => Cntrsrc::Fref,
            2 => Cntrsrc::Magn1,
            1 => Cntrsrc::Magn0,
            0 => Cntrsrc::Clk,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fref(&self) -> bool {
        *self == Cntrsrc::Fref
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_magn1(&self) -> bool {
        *self == Cntrsrc::Magn1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_magn0(&self) -> bool {
        *self == Cntrsrc::Magn0
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk(&self) -> bool {
        *self == Cntrsrc::Clk
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cptctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Cptctl> for bool {
    #[inline(always)]
    fn from(variant: Cptctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CPTCTL` reader - Internal. Only to be used through TI provided API."]
pub type CptctlR = crate::BitReader<Cptctl>;
impl CptctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cptctl {
        match self.bits {
            true => Cptctl::En,
            false => Cptctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cptctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cptctl::Dis
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cptsrc {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cptsrc> for u8 {
    #[inline(always)]
    fn from(variant: Cptsrc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cptsrc {
    type Ux = u8;
}
impl crate::IsEnum for Cptsrc {}
#[doc = "Field `CPTSRC` reader - Internal. Only to be used through TI provided API."]
pub type CptsrcR = crate::FieldReader<Cptsrc>;
impl CptsrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cptsrc> {
        match self.bits {
            63 => Some(Cptsrc::Allones),
            0 => Some(Cptsrc::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cptsrc::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cptsrc::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div3(&self) -> Div3R {
        Div3R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timctl(&self) -> TimctlR {
        TimctlR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timsrc(&self) -> TimsrcR {
        TimsrcR::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cntrctl(&self) -> CntrctlR {
        CntrctlR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cntrclr(&self) -> CntrclrR {
        CntrclrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cntrsrc(&self) -> CntrsrcR {
        CntrsrcR::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cptctl(&self) -> CptctlR {
        CptctlR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cptsrc(&self) -> CptsrcR {
        CptsrcR::new(((self.bits >> 24) & 0x3f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timctl_divby3out::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimctlDivby3outSpec;
impl crate::RegisterSpec for TimctlDivby3outSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timctl_divby3out::R`](R) reader structure"]
impl crate::Readable for TimctlDivby3outSpec {}
#[doc = "`reset()` method sets TIMCTL_DIVBY3OUT to value 0"]
impl crate::Resettable for TimctlDivby3outSpec {
    const RESET_VALUE: u32 = 0;
}
