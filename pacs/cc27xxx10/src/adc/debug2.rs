#[doc = "Register `DEBUG2` reader"]
pub type R = crate::R<Debug2Spec>;
#[doc = "Register `DEBUG2` writer"]
pub type W = crate::W<Debug2Spec>;
#[doc = "Field `VTOI_TESTMODE_EN` reader - Internal. Only to be used through TI provided API."]
pub type VtoiTestmodeEnR = crate::BitReader;
#[doc = "Field `VTOI_TESTMODE_EN` writer - Internal. Only to be used through TI provided API."]
pub type VtoiTestmodeEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `VTOI_CTRL` reader - Internal. Only to be used through TI provided API."]
pub type VtoiCtrlR = crate::FieldReader;
#[doc = "Field `VTOI_CTRL` writer - Internal. Only to be used through TI provided API."]
pub type VtoiCtrlW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vtoi_testmode_en(&self) -> VtoiTestmodeEnR {
        VtoiTestmodeEnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 28:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vtoi_ctrl(&self) -> VtoiCtrlR {
        VtoiCtrlR::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vtoi_testmode_en(&mut self) -> VtoiTestmodeEnW<'_, Debug2Spec> {
        VtoiTestmodeEnW::new(self, 24)
    }
    #[doc = "Bits 28:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vtoi_ctrl(&mut self) -> VtoiCtrlW<'_, Debug2Spec> {
        VtoiCtrlW::new(self, 28)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`debug2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`debug2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Debug2Spec;
impl crate::RegisterSpec for Debug2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`debug2::R`](R) reader structure"]
impl crate::Readable for Debug2Spec {}
#[doc = "`write(|w| ..)` method takes [`debug2::W`](W) writer structure"]
impl crate::Writable for Debug2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEBUG2 to value 0"]
impl crate::Resettable for Debug2Spec {}
