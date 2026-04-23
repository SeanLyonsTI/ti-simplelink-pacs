#[doc = "Register `ACTLR` reader"]
pub type R = crate::R<ActlrSpec>;
#[doc = "Register `ACTLR` writer"]
pub type W = crate::W<ActlrSpec>;
#[doc = "Field `DISMCYCINT` reader - Disable dual-issue."]
pub type DismcycintR = crate::BitReader;
#[doc = "Field `DISMCYCINT` writer - Disable dual-issue."]
pub type DismcycintW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RES0_4` reader - Reserved, RES0"]
pub type Res0_4R = crate::BitReader;
#[doc = "Field `DISFOLD` reader - Disable dual-issue."]
pub type DisfoldR = crate::BitReader;
#[doc = "Field `DISFOLD` writer - Disable dual-issue."]
pub type DisfoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RES0_3` reader - Reserved, RES0"]
pub type Res0_3R = crate::FieldReader;
#[doc = "Field `DISOOFP` reader - Disable out-of-order FP instruction completion"]
pub type DisoofpR = crate::BitReader;
#[doc = "Field `DISOOFP` writer - Disable out-of-order FP instruction completion"]
pub type DisoofpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FPEXCODIS` reader - Disable FPU exception outputs"]
pub type FpexcodisR = crate::BitReader;
#[doc = "Field `FPEXCODIS` writer - Disable FPU exception outputs"]
pub type FpexcodisW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RES0_2` reader - Reserved, RES0"]
pub type Res0_2R = crate::BitReader;
#[doc = "Field `DISITMATBFLUSH` reader - Disable ATB Flush"]
pub type DisitmatbflushR = crate::BitReader;
#[doc = "Field `DISITMATBFLUSH` writer - Disable ATB Flush"]
pub type DisitmatbflushW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SBIST` reader - Bit used internally by Software Test Library (STL)"]
pub type SbistR = crate::BitReader;
#[doc = "Field `SBIST` writer - Bit used internally by Software Test Library (STL)"]
pub type SbistW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RES0_1` reader - Reserved, RES0"]
pub type Res0_1R = crate::FieldReader<u16>;
#[doc = "Field `EXTEXCLALL` reader - External Exclusives Allowed with no MPU"]
pub type ExtexclallR = crate::BitReader;
#[doc = "Field `EXTEXCLALL` writer - External Exclusives Allowed with no MPU"]
pub type ExtexclallW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - Disable dual-issue."]
    #[inline(always)]
    pub fn dismcycint(&self) -> DismcycintR {
        DismcycintR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0_4(&self) -> Res0_4R {
        Res0_4R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Disable dual-issue."]
    #[inline(always)]
    pub fn disfold(&self) -> DisfoldR {
        DisfoldR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:8 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0_3(&self) -> Res0_3R {
        Res0_3R::new(((self.bits >> 3) & 0x3f) as u8)
    }
    #[doc = "Bit 9 - Disable out-of-order FP instruction completion"]
    #[inline(always)]
    pub fn disoofp(&self) -> DisoofpR {
        DisoofpR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Disable FPU exception outputs"]
    #[inline(always)]
    pub fn fpexcodis(&self) -> FpexcodisR {
        FpexcodisR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0_2(&self) -> Res0_2R {
        Res0_2R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Disable ATB Flush"]
    #[inline(always)]
    pub fn disitmatbflush(&self) -> DisitmatbflushR {
        DisitmatbflushR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Bit used internally by Software Test Library (STL)"]
    #[inline(always)]
    pub fn sbist(&self) -> SbistR {
        SbistR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:28 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0_1(&self) -> Res0_1R {
        Res0_1R::new(((self.bits >> 14) & 0x7fff) as u16)
    }
    #[doc = "Bit 29 - External Exclusives Allowed with no MPU"]
    #[inline(always)]
    pub fn extexclall(&self) -> ExtexclallR {
        ExtexclallR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Disable dual-issue."]
    #[inline(always)]
    #[must_use]
    pub fn dismcycint(&mut self) -> DismcycintW<ActlrSpec> {
        DismcycintW::new(self, 0)
    }
    #[doc = "Bit 2 - Disable dual-issue."]
    #[inline(always)]
    #[must_use]
    pub fn disfold(&mut self) -> DisfoldW<ActlrSpec> {
        DisfoldW::new(self, 2)
    }
    #[doc = "Bit 9 - Disable out-of-order FP instruction completion"]
    #[inline(always)]
    #[must_use]
    pub fn disoofp(&mut self) -> DisoofpW<ActlrSpec> {
        DisoofpW::new(self, 9)
    }
    #[doc = "Bit 10 - Disable FPU exception outputs"]
    #[inline(always)]
    #[must_use]
    pub fn fpexcodis(&mut self) -> FpexcodisW<ActlrSpec> {
        FpexcodisW::new(self, 10)
    }
    #[doc = "Bit 12 - Disable ATB Flush"]
    #[inline(always)]
    #[must_use]
    pub fn disitmatbflush(&mut self) -> DisitmatbflushW<ActlrSpec> {
        DisitmatbflushW::new(self, 12)
    }
    #[doc = "Bit 13 - Bit used internally by Software Test Library (STL)"]
    #[inline(always)]
    #[must_use]
    pub fn sbist(&mut self) -> SbistW<ActlrSpec> {
        SbistW::new(self, 13)
    }
    #[doc = "Bit 29 - External Exclusives Allowed with no MPU"]
    #[inline(always)]
    #[must_use]
    pub fn extexclall(&mut self) -> ExtexclallW<ActlrSpec> {
        ExtexclallW::new(self, 29)
    }
}
#[doc = "Provides IMPLEMENTATION DEFINED configuration and control options\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`actlr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`actlr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ActlrSpec;
impl crate::RegisterSpec for ActlrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`actlr::R`](R) reader structure"]
impl crate::Readable for ActlrSpec {}
#[doc = "`write(|w| ..)` method takes [`actlr::W`](W) writer structure"]
impl crate::Writable for ActlrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ACTLR to value 0"]
impl crate::Resettable for ActlrSpec {
    const RESET_VALUE: u32 = 0;
}
