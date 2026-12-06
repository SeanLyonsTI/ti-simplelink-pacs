#[doc = "Register `TEST2` reader"]
pub type R = crate::R<Test2Spec>;
#[doc = "Register `TEST2` writer"]
pub type W = crate::W<Test2Spec>;
#[doc = "Field `MUX_TEST_SEL` reader - Internal. Only to be used through TI provided API."]
pub type MuxTestSelR = crate::BitReader;
#[doc = "Field `MUX_TEST_SEL` writer - Internal. Only to be used through TI provided API."]
pub type MuxTestSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COMP_GAIN_TRIM` reader - Internal. Only to be used through TI provided API."]
pub type CompGainTrimR = crate::BitReader;
#[doc = "Field `COMP_GAIN_TRIM` writer - Internal. Only to be used through TI provided API."]
pub type CompGainTrimW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LATCH_TRIM_EN` reader - Internal. Only to be used through TI provided API."]
pub type LatchTrimEnR = crate::BitReader;
#[doc = "Field `LATCH_TRIM_EN` writer - Internal. Only to be used through TI provided API."]
pub type LatchTrimEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CDAC_OVST_EN` reader - Internal. Only to be used through TI provided API."]
pub type CdacOvstEnR = crate::BitReader;
#[doc = "Field `CDAC_OVST_EN` writer - Internal. Only to be used through TI provided API."]
pub type CdacOvstEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mux_test_sel(&self) -> MuxTestSelR {
        MuxTestSelR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn comp_gain_trim(&self) -> CompGainTrimR {
        CompGainTrimR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn latch_trim_en(&self) -> LatchTrimEnR {
        LatchTrimEnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cdac_ovst_en(&self) -> CdacOvstEnR {
        CdacOvstEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mux_test_sel(&mut self) -> MuxTestSelW<'_, Test2Spec> {
        MuxTestSelW::new(self, 8)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn comp_gain_trim(&mut self) -> CompGainTrimW<'_, Test2Spec> {
        CompGainTrimW::new(self, 20)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn latch_trim_en(&mut self) -> LatchTrimEnW<'_, Test2Spec> {
        LatchTrimEnW::new(self, 24)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cdac_ovst_en(&mut self) -> CdacOvstEnW<'_, Test2Spec> {
        CdacOvstEnW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`test2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`test2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Test2Spec;
impl crate::RegisterSpec for Test2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`test2::R`](R) reader structure"]
impl crate::Readable for Test2Spec {}
#[doc = "`write(|w| ..)` method takes [`test2::W`](W) writer structure"]
impl crate::Writable for Test2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TEST2 to value 0"]
impl crate::Resettable for Test2Spec {}
