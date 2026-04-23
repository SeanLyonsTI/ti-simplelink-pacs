#[doc = "Register `DIN31_28` reader"]
pub type R = crate::R<Din31_28Spec>;
#[doc = "Data input from DIO28\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio28 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio28> for bool {
    #[inline(always)]
    fn from(variant: Dio28) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO28` reader - Data input from DIO28"]
pub type Dio28R = crate::BitReader<Dio28>;
impl Dio28R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio28 {
        match self.bits {
            true => Dio28::One,
            false => Dio28::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio28::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio28::Zero
    }
}
#[doc = "Data input from DIO29\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio29 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio29> for bool {
    #[inline(always)]
    fn from(variant: Dio29) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO29` reader - Data input from DIO29"]
pub type Dio29R = crate::BitReader<Dio29>;
impl Dio29R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio29 {
        match self.bits {
            true => Dio29::One,
            false => Dio29::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio29::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio29::Zero
    }
}
#[doc = "Data input from DIO30\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dio30 {
    #[doc = "1: Input value is 1"]
    One = 1,
    #[doc = "0: Input value is 0"]
    Zero = 0,
}
impl From<Dio30> for bool {
    #[inline(always)]
    fn from(variant: Dio30) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIO30` reader - Data input from DIO30"]
pub type Dio30R = crate::BitReader<Dio30>;
impl Dio30R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dio30 {
        match self.bits {
            true => Dio30::One,
            false => Dio30::Zero,
        }
    }
    #[doc = "Input value is 1"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dio30::One
    }
    #[doc = "Input value is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dio30::Zero
    }
}
impl R {
    #[doc = "Bit 0 - Data input from DIO28"]
    #[inline(always)]
    pub fn dio28(&self) -> Dio28R {
        Dio28R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Data input from DIO29"]
    #[inline(always)]
    pub fn dio29(&self) -> Dio29R {
        Dio29R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 16 - Data input from DIO30"]
    #[inline(always)]
    pub fn dio30(&self) -> Dio30R {
        Dio30R::new(((self.bits >> 16) & 1) != 0)
    }
}
#[doc = "Alias register for byte access to DIN31_0\\[31:28\\]
bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`din31_28::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Din31_28Spec;
impl crate::RegisterSpec for Din31_28Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`din31_28::R`](R) reader structure"]
impl crate::Readable for Din31_28Spec {}
#[doc = "`reset()` method sets DIN31_28 to value 0"]
impl crate::Resettable for Din31_28Spec {
    const RESET_VALUE: u32 = 0;
}
