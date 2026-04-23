#[doc = "Register `MVFR0` reader"]
pub type R = crate::R<Mvfr0Spec>;
#[doc = "Register `MVFR0` writer"]
pub type W = crate::W<Mvfr0Spec>;
#[doc = "Field `SIMDReg` reader - Indicates size of FP register file"]
pub type SimdregR = crate::FieldReader;
#[doc = "Field `FPSP` reader - Indicates support for FP single-precision operations"]
pub type FpspR = crate::FieldReader;
#[doc = "Field `FPDP` reader - Indicates support for FP double-precision operations"]
pub type FpdpR = crate::FieldReader;
#[doc = "Field `RES0_1` reader - Reserved, RES0"]
pub type Res0_1R = crate::FieldReader;
#[doc = "Field `FPDivide` reader - Indicates the support for FP divide operations"]
pub type FpdivideR = crate::FieldReader;
#[doc = "Field `FPSqrt` reader - Indicates the support for FP square root operations"]
pub type FpsqrtR = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader;
#[doc = "Field `FPRound` reader - Indicates the rounding modes supported by the FP Extension"]
pub type FproundR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:3 - Indicates size of FP register file"]
    #[inline(always)]
    pub fn simdreg(&self) -> SimdregR {
        SimdregR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Indicates support for FP single-precision operations"]
    #[inline(always)]
    pub fn fpsp(&self) -> FpspR {
        FpspR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Indicates support for FP double-precision operations"]
    #[inline(always)]
    pub fn fpdp(&self) -> FpdpR {
        FpdpR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0_1(&self) -> Res0_1R {
        Res0_1R::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Indicates the support for FP divide operations"]
    #[inline(always)]
    pub fn fpdivide(&self) -> FpdivideR {
        FpdivideR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Indicates the support for FP square root operations"]
    #[inline(always)]
    pub fn fpsqrt(&self) -> FpsqrtR {
        FpsqrtR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Indicates the rounding modes supported by the FP Extension"]
    #[inline(always)]
    pub fn fpround(&self) -> FproundR {
        FproundR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {}
#[doc = "Describes the features provided by the Floating-point Extension\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mvfr0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mvfr0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mvfr0Spec;
impl crate::RegisterSpec for Mvfr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mvfr0::R`](R) reader structure"]
impl crate::Readable for Mvfr0Spec {}
#[doc = "`write(|w| ..)` method takes [`mvfr0::W`](W) writer structure"]
impl crate::Writable for Mvfr0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MVFR0 to value 0x1011_0021"]
impl crate::Resettable for Mvfr0Spec {
    const RESET_VALUE: u32 = 0x1011_0021;
}
