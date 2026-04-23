#[doc = "Register `CLKCFG1` reader"]
pub type R = crate::R<Clkcfg1Spec>;
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hsm {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Hsm> for bool {
    #[inline(always)]
    fn from(variant: Hsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HSM` reader - IP clock configuration"]
pub type HsmR = crate::BitReader<Hsm>;
impl HsmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hsm {
        match self.bits {
            true => Hsm::ClkEn,
            false => Hsm::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Hsm::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Hsm::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apu {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Apu> for bool {
    #[inline(always)]
    fn from(variant: Apu) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `APU` reader - IP clock configuration"]
pub type ApuR = crate::BitReader<Apu>;
impl ApuR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Apu {
        match self.bits {
            true => Apu::ClkEn,
            false => Apu::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Apu::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Apu::ClkDis
    }
}
#[doc = "IP clock configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mcan {
    #[doc = "1: Clock is enabled"]
    ClkEn = 1,
    #[doc = "0: Clock is disabled"]
    ClkDis = 0,
}
impl From<Mcan> for bool {
    #[inline(always)]
    fn from(variant: Mcan) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MCAN` reader - IP clock configuration"]
pub type McanR = crate::BitReader<Mcan>;
impl McanR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mcan {
        match self.bits {
            true => Mcan::ClkEn,
            false => Mcan::ClkDis,
        }
    }
    #[doc = "Clock is enabled"]
    #[inline(always)]
    pub fn is_clk_en(&self) -> bool {
        *self == Mcan::ClkEn
    }
    #[doc = "Clock is disabled"]
    #[inline(always)]
    pub fn is_clk_dis(&self) -> bool {
        *self == Mcan::ClkDis
    }
}
impl R {
    #[doc = "Bit 4 - IP clock configuration"]
    #[inline(always)]
    pub fn hsm(&self) -> HsmR {
        HsmR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - IP clock configuration"]
    #[inline(always)]
    pub fn apu(&self) -> ApuR {
        ApuR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - IP clock configuration"]
    #[inline(always)]
    pub fn mcan(&self) -> McanR {
        McanR::new(((self.bits >> 6) & 1) != 0)
    }
}
#[doc = "Clock Configuration Register 1. This register shows the IP clock configuration for the system. The configuration is updated through CLKENSET1 and CLKENCLR1.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`clkcfg1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Clkcfg1Spec;
impl crate::RegisterSpec for Clkcfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clkcfg1::R`](R) reader structure"]
impl crate::Readable for Clkcfg1Spec {}
#[doc = "`reset()` method sets CLKCFG1 to value 0"]
impl crate::Resettable for Clkcfg1Spec {
    const RESET_VALUE: u32 = 0;
}
