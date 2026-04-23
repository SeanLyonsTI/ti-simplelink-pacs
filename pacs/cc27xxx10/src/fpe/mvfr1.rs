#[doc = "Register `MVFR1` reader"]
pub type R = crate::R<Mvfr1Spec>;
#[doc = "Register `MVFR1` writer"]
pub type W = crate::W<Mvfr1Spec>;
#[doc = "Field `FPFtZ` reader - Indicates whether subnormals are always flushed-to-zero"]
pub type FpftZR = crate::FieldReader;
#[doc = "Field `FPDNaN` reader - Indicates whether the FP hardware implementation supports NaN propagation"]
pub type FpdnaNR = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u16>;
#[doc = "Field `FPHP` reader - Indicates whether the FP Extension implements half-precision FP conversion instructions"]
pub type FphpR = crate::FieldReader;
#[doc = "Field `FMAC` reader - Indicates whether the FP Extension implements the fused multiply accumulate instructions"]
pub type FmacR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:3 - Indicates whether subnormals are always flushed-to-zero"]
    #[inline(always)]
    pub fn fpft_z(&self) -> FpftZR {
        FpftZR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Indicates whether the FP hardware implementation supports NaN propagation"]
    #[inline(always)]
    pub fn fpdna_n(&self) -> FpdnaNR {
        FpdnaNR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:23 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new(((self.bits >> 8) & 0xffff) as u16)
    }
    #[doc = "Bits 24:27 - Indicates whether the FP Extension implements half-precision FP conversion instructions"]
    #[inline(always)]
    pub fn fphp(&self) -> FphpR {
        FphpR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Indicates whether the FP Extension implements the fused multiply accumulate instructions"]
    #[inline(always)]
    pub fn fmac(&self) -> FmacR {
        FmacR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {}
#[doc = "Describes the features provided by the Floating-point Extension\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mvfr1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mvfr1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mvfr1Spec;
impl crate::RegisterSpec for Mvfr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mvfr1::R`](R) reader structure"]
impl crate::Readable for Mvfr1Spec {}
#[doc = "`write(|w| ..)` method takes [`mvfr1::W`](W) writer structure"]
impl crate::Writable for Mvfr1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MVFR1 to value 0x1100_0011"]
impl crate::Resettable for Mvfr1Spec {
    const RESET_VALUE: u32 = 0x1100_0011;
}
