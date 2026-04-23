#[doc = "Register `SPIN` reader"]
pub type R = crate::R<SpinSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 255"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Opt {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Opt> for u8 {
    #[inline(always)]
    fn from(variant: Opt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Opt {
    type Ux = u8;
}
impl crate::IsEnum for Opt {}
#[doc = "Field `OPT` reader - Internal. Only to be used through TI provided API."]
pub type OptR = crate::FieldReader<Opt>;
impl OptR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Opt> {
        match self.bits {
            255 => Some(Opt::Allones),
            0 => Some(Opt::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Opt::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Opt::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn opt(&self) -> OptR {
        OptR::new((self.bits & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spin::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SpinSpec;
impl crate::RegisterSpec for SpinSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`spin::R`](R) reader structure"]
impl crate::Readable for SpinSpec {}
#[doc = "`reset()` method sets SPIN to value 0xff"]
impl crate::Resettable for SpinSpec {
    const RESET_VALUE: u32 = 0xff;
}
