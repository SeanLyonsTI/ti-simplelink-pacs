#[doc = "Register `FPDSCR` reader"]
pub type R = crate::R<FpdscrSpec>;
#[doc = "Register `FPDSCR` writer"]
pub type W = crate::W<FpdscrSpec>;
#[doc = "Field `RES0_1` reader - Reserved, RES0"]
pub type Res0_1R = crate::FieldReader<u32>;
#[doc = "Field `RMode` reader - Default value for FPSCR.RMode"]
pub type RmodeR = crate::FieldReader;
#[doc = "Field `RMode` writer - Default value for FPSCR.RMode"]
pub type RmodeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `FZ` reader - Default value for FPSCR.FZ"]
pub type FzR = crate::BitReader;
#[doc = "Field `FZ` writer - Default value for FPSCR.FZ"]
pub type FzW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DN` reader - Default value for FPSCR.DN"]
pub type DnR = crate::BitReader;
#[doc = "Field `DN` writer - Default value for FPSCR.DN"]
pub type DnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AHP` reader - Default value for FPSCR.AHP"]
pub type AhpR = crate::BitReader;
#[doc = "Field `AHP` writer - Default value for FPSCR.AHP"]
pub type AhpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader;
impl R {
    #[doc = "Bits 0:21 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0_1(&self) -> Res0_1R {
        Res0_1R::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bits 22:23 - Default value for FPSCR.RMode"]
    #[inline(always)]
    pub fn rmode(&self) -> RmodeR {
        RmodeR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24 - Default value for FPSCR.FZ"]
    #[inline(always)]
    pub fn fz(&self) -> FzR {
        FzR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Default value for FPSCR.DN"]
    #[inline(always)]
    pub fn dn(&self) -> DnR {
        DnR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Default value for FPSCR.AHP"]
    #[inline(always)]
    pub fn ahp(&self) -> AhpR {
        AhpR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 22:23 - Default value for FPSCR.RMode"]
    #[inline(always)]
    pub fn rmode(&mut self) -> RmodeW<'_, FpdscrSpec> {
        RmodeW::new(self, 22)
    }
    #[doc = "Bit 24 - Default value for FPSCR.FZ"]
    #[inline(always)]
    pub fn fz(&mut self) -> FzW<'_, FpdscrSpec> {
        FzW::new(self, 24)
    }
    #[doc = "Bit 25 - Default value for FPSCR.DN"]
    #[inline(always)]
    pub fn dn(&mut self) -> DnW<'_, FpdscrSpec> {
        DnW::new(self, 25)
    }
    #[doc = "Bit 26 - Default value for FPSCR.AHP"]
    #[inline(always)]
    pub fn ahp(&mut self) -> AhpW<'_, FpdscrSpec> {
        AhpW::new(self, 26)
    }
}
#[doc = "Holds the default values for the floating-point status control data that the PE assigns to the FPSCR when it creates a new floating-point context\n\nYou can [`read`](crate::Reg::read) this register and get [`fpdscr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fpdscr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FpdscrSpec;
impl crate::RegisterSpec for FpdscrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fpdscr::R`](R) reader structure"]
impl crate::Readable for FpdscrSpec {}
#[doc = "`write(|w| ..)` method takes [`fpdscr::W`](W) writer structure"]
impl crate::Writable for FpdscrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FPDSCR to value 0"]
impl crate::Resettable for FpdscrSpec {}
