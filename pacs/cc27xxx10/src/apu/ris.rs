#[doc = "Register `RIS` reader"]
pub type R = crate::R<RisSpec>;
#[doc = "APU API finished. This flag is set when an API call is finished.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Api {
    #[doc = "1: The bit is 1"]
    Yes = 1,
    #[doc = "0: The bit is 0"]
    Zero = 0,
}
impl From<Api> for bool {
    #[inline(always)]
    fn from(variant: Api) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `API` reader - APU API finished. This flag is set when an API call is finished."]
pub type ApiR = crate::BitReader<Api>;
impl ApiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Api {
        match self.bits {
            true => Api::Yes,
            false => Api::Zero,
        }
    }
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn is_yes(&self) -> bool {
        *self == Api::Yes
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Api::Zero
    }
}
#[doc = "Software defined interrupt. Not in use.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soft1 {
    #[doc = "1: The bit is 1"]
    Yes = 1,
    #[doc = "0: The bit is 0"]
    Zero = 0,
}
impl From<Soft1> for bool {
    #[inline(always)]
    fn from(variant: Soft1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SOFT1` reader - Software defined interrupt. Not in use."]
pub type Soft1R = crate::BitReader<Soft1>;
impl Soft1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Soft1 {
        match self.bits {
            true => Soft1::Yes,
            false => Soft1::Zero,
        }
    }
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn is_yes(&self) -> bool {
        *self == Soft1::Yes
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Soft1::Zero
    }
}
#[doc = "Software defined interrupt. Not in use.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soft2 {
    #[doc = "1: The bit is 1"]
    Yes = 1,
    #[doc = "0: The bit is 0"]
    Zero = 0,
}
impl From<Soft2> for bool {
    #[inline(always)]
    fn from(variant: Soft2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SOFT2` reader - Software defined interrupt. Not in use."]
pub type Soft2R = crate::BitReader<Soft2>;
impl Soft2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Soft2 {
        match self.bits {
            true => Soft2::Yes,
            false => Soft2::Zero,
        }
    }
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn is_yes(&self) -> bool {
        *self == Soft2::Yes
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Soft2::Zero
    }
}
#[doc = "Hardware defined interrupt triggered on msgbox write.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msgbox {
    #[doc = "1: The bit is 1"]
    Yes = 1,
    #[doc = "0: The bit is 0"]
    Zero = 0,
}
impl From<Msgbox> for bool {
    #[inline(always)]
    fn from(variant: Msgbox) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MSGBOX` reader - Hardware defined interrupt triggered on msgbox write."]
pub type MsgboxR = crate::BitReader<Msgbox>;
impl MsgboxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Msgbox {
        match self.bits {
            true => Msgbox::Yes,
            false => Msgbox::Zero,
        }
    }
    #[doc = "The bit is 1"]
    #[inline(always)]
    pub fn is_yes(&self) -> bool {
        *self == Msgbox::Yes
    }
    #[doc = "The bit is 0"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Msgbox::Zero
    }
}
impl R {
    #[doc = "Bit 0 - APU API finished. This flag is set when an API call is finished."]
    #[inline(always)]
    pub fn api(&self) -> ApiR {
        ApiR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Software defined interrupt. Not in use."]
    #[inline(always)]
    pub fn soft1(&self) -> Soft1R {
        Soft1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Software defined interrupt. Not in use."]
    #[inline(always)]
    pub fn soft2(&self) -> Soft2R {
        Soft2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Hardware defined interrupt triggered on msgbox write."]
    #[inline(always)]
    pub fn msgbox(&self) -> MsgboxR {
        MsgboxR::new(((self.bits >> 3) & 1) != 0)
    }
}
#[doc = "Raw interrupt flag register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ris::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RisSpec;
impl crate::RegisterSpec for RisSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ris::R`](R) reader structure"]
impl crate::Readable for RisSpec {}
#[doc = "`reset()` method sets RIS to value 0"]
impl crate::Resettable for RisSpec {
    const RESET_VALUE: u32 = 0;
}
