#[doc = "Register `RXFHRD` reader"]
pub type R = crate::R<RxfhrdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Data {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Data> for u16 {
    #[inline(always)]
    fn from(variant: Data) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Data {
    type Ux = u16;
}
impl crate::IsEnum for Data {}
#[doc = "Field `DATA` reader - Internal. Only to be used through TI provided API."]
pub type DataR = crate::FieldReader<Data>;
impl DataR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Data> {
        match self.bits {
            65535 => Some(Data::Allones),
            0 => Some(Data::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Data::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Data::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn data(&self) -> DataR {
        DataR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfhrd::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxfhrdSpec;
impl crate::RegisterSpec for RxfhrdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxfhrd::R`](R) reader structure"]
impl crate::Readable for RxfhrdSpec {}
#[doc = "`reset()` method sets RXFHRD to value 0"]
impl crate::Resettable for RxfhrdSpec {
    const RESET_VALUE: u32 = 0;
}
