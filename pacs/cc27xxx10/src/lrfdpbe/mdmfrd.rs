#[doc = "Register `MDMFRD` reader"]
pub type R = crate::R<MdmfrdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Payloadout {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Payloadout> for u16 {
    #[inline(always)]
    fn from(variant: Payloadout) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Payloadout {
    type Ux = u16;
}
impl crate::IsEnum for Payloadout {}
#[doc = "Field `PAYLOADOUT` reader - Internal. Only to be used through TI provided API."]
pub type PayloadoutR = crate::FieldReader<Payloadout>;
impl PayloadoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Payloadout> {
        match self.bits {
            65535 => Some(Payloadout::Allones),
            0 => Some(Payloadout::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Payloadout::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Payloadout::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn payloadout(&self) -> PayloadoutR {
        PayloadoutR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfrd::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmfrdSpec;
impl crate::RegisterSpec for MdmfrdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmfrd::R`](R) reader structure"]
impl crate::Readable for MdmfrdSpec {}
#[doc = "`reset()` method sets MDMFRD to value 0"]
impl crate::Resettable for MdmfrdSpec {
    const RESET_VALUE: u32 = 0;
}
