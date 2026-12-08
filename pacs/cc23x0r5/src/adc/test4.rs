#[doc = "Register `TEST4` reader"]
pub type R = crate::R<Test4Spec>;
#[doc = "Register `TEST4` writer"]
pub type W = crate::W<Test4Spec>;
#[doc = "Field `CAL_STEP_SEL` reader - Internal. Only to be used through TI provided API."]
pub type CalStepSelR = crate::FieldReader;
#[doc = "Field `CAL_STEP_SEL` writer - Internal. Only to be used through TI provided API."]
pub type CalStepSelW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `CAL_MODE_EN` reader - Internal. Only to be used through TI provided API."]
pub type CalModeEnR = crate::BitReader;
#[doc = "Field `CAL_MODE_EN` writer - Internal. Only to be used through TI provided API."]
pub type CalModeEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HW_STEP_SEL_DIS` reader - Internal. Only to be used through TI provided API."]
pub type HwStepSelDisR = crate::BitReader;
#[doc = "Field `HW_STEP_SEL_DIS` writer - Internal. Only to be used through TI provided API."]
pub type HwStepSelDisW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 16:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal_step_sel(&self) -> CalStepSelR {
        CalStepSelR::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal_mode_en(&self) -> CalModeEnR {
        CalModeEnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw_step_sel_dis(&self) -> HwStepSelDisR {
        HwStepSelDisR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 16:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal_step_sel(&mut self) -> CalStepSelW<'_, Test4Spec> {
        CalStepSelW::new(self, 16)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal_mode_en(&mut self) -> CalModeEnW<'_, Test4Spec> {
        CalModeEnW::new(self, 24)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw_step_sel_dis(&mut self) -> HwStepSelDisW<'_, Test4Spec> {
        HwStepSelDisW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`test4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`test4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Test4Spec;
impl crate::RegisterSpec for Test4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`test4::R`](R) reader structure"]
impl crate::Readable for Test4Spec {}
#[doc = "`write(|w| ..)` method takes [`test4::W`](W) writer structure"]
impl crate::Writable for Test4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TEST4 to value 0"]
impl crate::Resettable for Test4Spec {}
