#[doc = "Register `TRIM0` reader"]
pub type R = crate::R<Trim0Spec>;
#[doc = "Register `TRIM0` writer"]
pub type W = crate::W<Trim0Spec>;
#[doc = "Field `HFOSC_COARSE` reader - Internal. Only to be used through TI provided API."]
pub type HfoscCoarseR = crate::FieldReader;
#[doc = "Field `HFOSC_COARSE` writer - Internal. Only to be used through TI provided API."]
pub type HfoscCoarseW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `HFOSC_CAP` reader - Internal. Only to be used through TI provided API."]
pub type HfoscCapR = crate::FieldReader;
#[doc = "Field `HFOSC_CAP` writer - Internal. Only to be used through TI provided API."]
pub type HfoscCapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosc_coarse(&self) -> HfoscCoarseR {
        HfoscCoarseR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosc_cap(&self) -> HfoscCapR {
        HfoscCapR::new(((self.bits >> 5) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosc_coarse(&mut self) -> HfoscCoarseW<'_, Trim0Spec> {
        HfoscCoarseW::new(self, 0)
    }
    #[doc = "Bits 5:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosc_cap(&mut self) -> HfoscCapW<'_, Trim0Spec> {
        HfoscCapW::new(self, 5)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`trim0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`trim0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Trim0Spec;
impl crate::RegisterSpec for Trim0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trim0::R`](R) reader structure"]
impl crate::Readable for Trim0Spec {}
#[doc = "`write(|w| ..)` method takes [`trim0::W`](W) writer structure"]
impl crate::Writable for Trim0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TRIM0 to value 0"]
impl crate::Resettable for Trim0Spec {}
