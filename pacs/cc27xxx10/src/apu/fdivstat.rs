#[doc = "Register `FDIVSTAT` reader"]
pub type R = crate::R<FdivstatSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Divzero {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Set = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Clear = 0,
}
impl From<Divzero> for bool {
    #[inline(always)]
    fn from(variant: Divzero) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIVZERO` reader - Internal. Only to be used through TI provided API."]
pub type DivzeroR = crate::BitReader<Divzero>;
impl DivzeroR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Divzero {
        match self.bits {
            true => Divzero::Set,
            false => Divzero::Clear,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Divzero::Set
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clear(&self) -> bool {
        *self == Divzero::Clear
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divzero(&self) -> DivzeroR {
        DivzeroR::new((self.bits & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fdivstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FdivstatSpec;
impl crate::RegisterSpec for FdivstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fdivstat::R`](R) reader structure"]
impl crate::Readable for FdivstatSpec {}
#[doc = "`reset()` method sets FDIVSTAT to value 0"]
impl crate::Resettable for FdivstatSpec {
    const RESET_VALUE: u32 = 0;
}
