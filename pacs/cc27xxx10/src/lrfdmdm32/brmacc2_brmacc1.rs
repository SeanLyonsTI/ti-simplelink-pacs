#[doc = "Register `BRMACC2_BRMACC1` reader"]
pub type R = crate::R<Brmacc2Brmacc1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Metric00 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Metric00> for u8 {
    #[inline(always)]
    fn from(variant: Metric00) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Metric00 {
    type Ux = u8;
}
impl crate::IsEnum for Metric00 {}
#[doc = "Field `METRIC00` reader - Internal. Only to be used through TI provided API."]
pub type Metric00R = crate::FieldReader<Metric00>;
impl Metric00R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Metric00> {
        match self.bits {
            255 => Some(Metric00::Allones),
            0 => Some(Metric00::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Metric00::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Metric00::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Metric01 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Metric01> for u8 {
    #[inline(always)]
    fn from(variant: Metric01) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Metric01 {
    type Ux = u8;
}
impl crate::IsEnum for Metric01 {}
#[doc = "Field `METRIC01` reader - Internal. Only to be used through TI provided API."]
pub type Metric01R = crate::FieldReader<Metric01>;
impl Metric01R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Metric01> {
        match self.bits {
            255 => Some(Metric01::Allones),
            0 => Some(Metric01::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Metric01::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Metric01::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Metric10 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Metric10> for u8 {
    #[inline(always)]
    fn from(variant: Metric10) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Metric10 {
    type Ux = u8;
}
impl crate::IsEnum for Metric10 {}
#[doc = "Field `METRIC10` reader - Internal. Only to be used through TI provided API."]
pub type Metric10R = crate::FieldReader<Metric10>;
impl Metric10R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Metric10> {
        match self.bits {
            255 => Some(Metric10::Allones),
            0 => Some(Metric10::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Metric10::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Metric10::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Metric11 {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Metric11> for u8 {
    #[inline(always)]
    fn from(variant: Metric11) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Metric11 {
    type Ux = u8;
}
impl crate::IsEnum for Metric11 {}
#[doc = "Field `METRIC11` reader - Internal. Only to be used through TI provided API."]
pub type Metric11R = crate::FieldReader<Metric11>;
impl Metric11R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Metric11> {
        match self.bits {
            255 => Some(Metric11::Allones),
            0 => Some(Metric11::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Metric11::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Metric11::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn metric00(&self) -> Metric00R {
        Metric00R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn metric01(&self) -> Metric01R {
        Metric01R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn metric10(&self) -> Metric10R {
        Metric10R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn metric11(&self) -> Metric11R {
        Metric11R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`brmacc2_brmacc1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Brmacc2Brmacc1Spec;
impl crate::RegisterSpec for Brmacc2Brmacc1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`brmacc2_brmacc1::R`](R) reader structure"]
impl crate::Readable for Brmacc2Brmacc1Spec {}
#[doc = "`reset()` method sets BRMACC2_BRMACC1 to value 0"]
impl crate::Resettable for Brmacc2Brmacc1Spec {
    const RESET_VALUE: u32 = 0;
}
