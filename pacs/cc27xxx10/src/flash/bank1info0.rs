#[doc = "Register `BANK1INFO0` reader"]
pub type R = crate::R<Bank1info0Spec>;
#[doc = "Main region size in sectors Minimum: 0x8 (8) Maximum: 0x200 (512)\n\nValue on reset: 256"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Mainsize {
    #[doc = "512: Maximum value of MAINSIZE"]
    Maxsectors = 512,
    #[doc = "8: Minimum value of MAINSIZE"]
    Minsectors = 8,
}
impl From<Mainsize> for u16 {
    #[inline(always)]
    fn from(variant: Mainsize) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mainsize {
    type Ux = u16;
}
impl crate::IsEnum for Mainsize {}
#[doc = "Field `MAINSIZE` reader - Main region size in sectors Minimum: 0x8 (8) Maximum: 0x200 (512)"]
pub type MainsizeR = crate::FieldReader<Mainsize>;
impl MainsizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mainsize> {
        match self.bits {
            512 => Some(Mainsize::Maxsectors),
            8 => Some(Mainsize::Minsectors),
            _ => None,
        }
    }
    #[doc = "Maximum value of MAINSIZE"]
    #[inline(always)]
    pub fn is_maxsectors(&self) -> bool {
        *self == Mainsize::Maxsectors
    }
    #[doc = "Minimum value of MAINSIZE"]
    #[inline(always)]
    pub fn is_minsectors(&self) -> bool {
        *self == Mainsize::Minsectors
    }
}
impl R {
    #[doc = "Bits 0:11 - Main region size in sectors Minimum: 0x8 (8) Maximum: 0x200 (512)"]
    #[inline(always)]
    pub fn mainsize(&self) -> MainsizeR {
        MainsizeR::new((self.bits & 0x0fff) as u16)
    }
}
#[doc = "Bank Info 0 Register for bank 1. Read only register detailing information about Main region size in the bank.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`bank1info0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Bank1info0Spec;
impl crate::RegisterSpec for Bank1info0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bank1info0::R`](R) reader structure"]
impl crate::Readable for Bank1info0Spec {}
#[doc = "`reset()` method sets BANK1INFO0 to value 0x0100"]
impl crate::Resettable for Bank1info0Spec {
    const RESET_VALUE: u32 = 0x0100;
}
