#[doc = "Register `FREQ` reader"]
pub type R = crate::R<FreqSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Offset {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Offset> for u16 {
    #[inline(always)]
    fn from(variant: Offset) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Offset {
    type Ux = u16;
}
impl crate::IsEnum for Offset {}
#[doc = "Field `OFFSET` reader - Internal. Only to be used through TI provided API."]
pub type OffsetR = crate::FieldReader<Offset>;
impl OffsetR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Offset> {
        match self.bits {
            65535 => Some(Offset::Allones),
            0 => Some(Offset::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Offset::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Offset::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn offset(&self) -> OffsetR {
        OffsetR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`freq::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FreqSpec;
impl crate::RegisterSpec for FreqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq::R`](R) reader structure"]
impl crate::Readable for FreqSpec {}
#[doc = "`reset()` method sets FREQ to value 0"]
impl crate::Resettable for FreqSpec {
    const RESET_VALUE: u32 = 0;
}
