#[doc = "Register `GPI_CALRES` reader"]
pub type R = crate::R<GpiCalresSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Crscode {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Crscode> for u8 {
    #[inline(always)]
    fn from(variant: Crscode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Crscode {
    type Ux = u8;
}
impl crate::IsEnum for Crscode {}
#[doc = "Field `CRSCODE` reader - Internal. Only to be used through TI provided API."]
pub type CrscodeR = crate::FieldReader<Crscode>;
impl CrscodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Crscode> {
        match self.bits {
            15 => Some(Crscode::Allones),
            0 => Some(Crscode::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Crscode::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Crscode::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Midcode {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Midcode> for u8 {
    #[inline(always)]
    fn from(variant: Midcode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Midcode {
    type Ux = u8;
}
impl crate::IsEnum for Midcode {}
#[doc = "Field `MIDCODE` reader - Internal. Only to be used through TI provided API."]
pub type MidcodeR = crate::FieldReader<Midcode>;
impl MidcodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Midcode> {
        match self.bits {
            63 => Some(Midcode::Allones),
            0 => Some(Midcode::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Midcode::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Midcode::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpi0> for bool {
    #[inline(always)]
    fn from(variant: Gpi0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI0` reader - Internal. Only to be used through TI provided API."]
pub type Gpi0R = crate::BitReader<Gpi0>;
impl Gpi0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi0 {
        match self.bits {
            true => Gpi0::One,
            false => Gpi0::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpi0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpi0::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpi1> for bool {
    #[inline(always)]
    fn from(variant: Gpi1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI1` reader - Internal. Only to be used through TI provided API."]
pub type Gpi1R = crate::BitReader<Gpi1>;
impl Gpi1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi1 {
        match self.bits {
            true => Gpi1::One,
            false => Gpi1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpi1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpi1::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpi2> for bool {
    #[inline(always)]
    fn from(variant: Gpi2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI2` reader - Internal. Only to be used through TI provided API."]
pub type Gpi2R = crate::BitReader<Gpi2>;
impl Gpi2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi2 {
        match self.bits {
            true => Gpi2::One,
            false => Gpi2::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpi2::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpi2::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpi3> for bool {
    #[inline(always)]
    fn from(variant: Gpi3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI3` reader - Internal. Only to be used through TI provided API."]
pub type Gpi3R = crate::BitReader<Gpi3>;
impl Gpi3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi3 {
        match self.bits {
            true => Gpi3::One,
            false => Gpi3::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpi3::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpi3::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi4 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpi4> for bool {
    #[inline(always)]
    fn from(variant: Gpi4) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI4` reader - Internal. Only to be used through TI provided API."]
pub type Gpi4R = crate::BitReader<Gpi4>;
impl Gpi4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi4 {
        match self.bits {
            true => Gpi4::One,
            false => Gpi4::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpi4::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpi4::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpi5> for bool {
    #[inline(always)]
    fn from(variant: Gpi5) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI5` reader - Internal. Only to be used through TI provided API."]
pub type Gpi5R = crate::BitReader<Gpi5>;
impl Gpi5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi5 {
        match self.bits {
            true => Gpi5::One,
            false => Gpi5::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpi5::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpi5::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi6 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpi6> for bool {
    #[inline(always)]
    fn from(variant: Gpi6) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI6` reader - Internal. Only to be used through TI provided API."]
pub type Gpi6R = crate::BitReader<Gpi6>;
impl Gpi6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi6 {
        match self.bits {
            true => Gpi6::One,
            false => Gpi6::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpi6::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpi6::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpi7> for bool {
    #[inline(always)]
    fn from(variant: Gpi7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI7` reader - Internal. Only to be used through TI provided API."]
pub type Gpi7R = crate::BitReader<Gpi7>;
impl Gpi7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi7 {
        match self.bits {
            true => Gpi7::One,
            false => Gpi7::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpi7::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpi7::Zero
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn crscode(&self) -> CrscodeR {
        CrscodeR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn midcode(&self) -> MidcodeR {
        MidcodeR::new(((self.bits >> 4) & 0x3f) as u8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi0(&self) -> Gpi0R {
        Gpi0R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi1(&self) -> Gpi1R {
        Gpi1R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi2(&self) -> Gpi2R {
        Gpi2R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi3(&self) -> Gpi3R {
        Gpi3R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi4(&self) -> Gpi4R {
        Gpi4R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi5(&self) -> Gpi5R {
        Gpi5R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi6(&self) -> Gpi6R {
        Gpi6R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi7(&self) -> Gpi7R {
        Gpi7R::new(((self.bits >> 23) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpi_calres::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpiCalresSpec;
impl crate::RegisterSpec for GpiCalresSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpi_calres::R`](R) reader structure"]
impl crate::Readable for GpiCalresSpec {}
#[doc = "`reset()` method sets GPI_CALRES to value 0"]
impl crate::Resettable for GpiCalresSpec {
    const RESET_VALUE: u32 = 0;
}
