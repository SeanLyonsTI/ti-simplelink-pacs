#[doc = "Register `DIVBY3OUT` reader"]
pub type R = crate::R<Divby3outSpec>;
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
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div3(&self) -> Div3R {
        Div3R::new((self.bits & 0x0f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`divby3out::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Divby3outSpec;
impl crate::RegisterSpec for Divby3outSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`divby3out::R`](R) reader structure"]
impl crate::Readable for Divby3outSpec {}
#[doc = "`reset()` method sets DIVBY3OUT to value 0"]
impl crate::Resettable for Divby3outSpec {
    const RESET_VALUE: u32 = 0;
}
