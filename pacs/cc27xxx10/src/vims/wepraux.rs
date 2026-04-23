#[doc = "Register `WEPRAUX` reader"]
pub type R = crate::R<WeprauxSpec>;
#[doc = "Register `WEPRAUX` writer"]
pub type W = crate::W<WeprauxSpec>;
#[doc = "Field `CCFG` reader - Write/Erase Protection for CCFG"]
pub type CcfgR = crate::BitReader;
#[doc = "Field `CCFG` writer - Write/Erase Protection for CCFG"]
pub type CcfgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FCFG` reader - Write/Erase Protection for FCFG"]
pub type FcfgR = crate::BitReader;
#[doc = "Field `FCFG` writer - Write/Erase Protection for FCFG"]
pub type FcfgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ENGR` reader - Write/Erase Protection for ENGR"]
pub type EngrR = crate::BitReader;
#[doc = "Field `ENGR` writer - Write/Erase Protection for ENGR"]
pub type EngrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCFG` reader - Write/Erase Protection for SCFG"]
pub type ScfgR = crate::BitReader;
#[doc = "Field `SCFG` writer - Write/Erase Protection for SCFG"]
pub type ScfgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `VLOG` reader - Write/Erase Protection for VLOG"]
pub type VlogR = crate::BitReader;
#[doc = "Field `VLOG` writer - Write/Erase Protection for VLOG"]
pub type VlogW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Write/Erase Protection for CCFG"]
    #[inline(always)]
    pub fn ccfg(&self) -> CcfgR {
        CcfgR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write/Erase Protection for FCFG"]
    #[inline(always)]
    pub fn fcfg(&self) -> FcfgR {
        FcfgR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Write/Erase Protection for ENGR"]
    #[inline(always)]
    pub fn engr(&self) -> EngrR {
        EngrR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Write/Erase Protection for SCFG"]
    #[inline(always)]
    pub fn scfg(&self) -> ScfgR {
        ScfgR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Write/Erase Protection for VLOG"]
    #[inline(always)]
    pub fn vlog(&self) -> VlogR {
        VlogR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Write/Erase Protection for CCFG"]
    #[inline(always)]
    #[must_use]
    pub fn ccfg(&mut self) -> CcfgW<WeprauxSpec> {
        CcfgW::new(self, 0)
    }
    #[doc = "Bit 1 - Write/Erase Protection for FCFG"]
    #[inline(always)]
    #[must_use]
    pub fn fcfg(&mut self) -> FcfgW<WeprauxSpec> {
        FcfgW::new(self, 1)
    }
    #[doc = "Bit 2 - Write/Erase Protection for ENGR"]
    #[inline(always)]
    #[must_use]
    pub fn engr(&mut self) -> EngrW<WeprauxSpec> {
        EngrW::new(self, 2)
    }
    #[doc = "Bit 3 - Write/Erase Protection for SCFG"]
    #[inline(always)]
    #[must_use]
    pub fn scfg(&mut self) -> ScfgW<WeprauxSpec> {
        ScfgW::new(self, 3)
    }
    #[doc = "Bit 4 - Write/Erase Protection for VLOG"]
    #[inline(always)]
    #[must_use]
    pub fn vlog(&mut self) -> VlogW<WeprauxSpec> {
        VlogW::new(self, 4)
    }
}
#[doc = "Write Erase Protect Auxillary. Flash Write/Erase protection for Non-Main, TRIM and ENGR Regions. This register is sticky 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wepraux::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wepraux::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WeprauxSpec;
impl crate::RegisterSpec for WeprauxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wepraux::R`](R) reader structure"]
impl crate::Readable for WeprauxSpec {}
#[doc = "`write(|w| ..)` method takes [`wepraux::W`](W) writer structure"]
impl crate::Writable for WeprauxSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets WEPRAUX to value 0x1f"]
impl crate::Resettable for WeprauxSpec {
    const RESET_VALUE: u32 = 0x1f;
}
