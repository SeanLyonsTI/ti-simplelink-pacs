#[doc = "Register `RFEDATOUT0_MDMLQI` reader"]
pub type R = crate::R<Rfedatout0MdmlqiSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MdmlqiVal {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<MdmlqiVal> for u8 {
    #[inline(always)]
    fn from(variant: MdmlqiVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MdmlqiVal {
    type Ux = u8;
}
impl crate::IsEnum for MdmlqiVal {}
#[doc = "Field `MDMLQI_VAL` reader - Internal. Only to be used through TI provided API."]
pub type MdmlqiValR = crate::FieldReader<MdmlqiVal>;
impl MdmlqiValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MdmlqiVal> {
        match self.bits {
            255 => Some(MdmlqiVal::Allones),
            0 => Some(MdmlqiVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == MdmlqiVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == MdmlqiVal::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Rfedatout0Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Rfedatout0Val> for u16 {
    #[inline(always)]
    fn from(variant: Rfedatout0Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rfedatout0Val {
    type Ux = u16;
}
impl crate::IsEnum for Rfedatout0Val {}
#[doc = "Field `RFEDATOUT0_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Rfedatout0ValR = crate::FieldReader<Rfedatout0Val>;
impl Rfedatout0ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rfedatout0Val> {
        match self.bits {
            65535 => Some(Rfedatout0Val::Allones),
            0 => Some(Rfedatout0Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Rfedatout0Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Rfedatout0Val::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmlqi_val(&self) -> MdmlqiValR {
        MdmlqiValR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfedatout0_val(&self) -> Rfedatout0ValR {
        Rfedatout0ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfedatout0_mdmlqi::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rfedatout0MdmlqiSpec;
impl crate::RegisterSpec for Rfedatout0MdmlqiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfedatout0_mdmlqi::R`](R) reader structure"]
impl crate::Readable for Rfedatout0MdmlqiSpec {}
#[doc = "`reset()` method sets RFEDATOUT0_MDMLQI to value 0"]
impl crate::Resettable for Rfedatout0MdmlqiSpec {
    const RESET_VALUE: u32 = 0;
}
