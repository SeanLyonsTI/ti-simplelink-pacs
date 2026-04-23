#[doc = "Register `TRIM0` reader"]
pub type R = crate::R<Trim0Spec>;
#[doc = "Register `TRIM0` writer"]
pub type W = crate::W<Trim0Spec>;
#[doc = "Field `HFOSC_COARSE` reader - Internal. Only to be used through TI provided API."]
pub type HfoscCoarseR = crate::FieldReader;
#[doc = "Field `HFOSC_COARSE` writer - Internal. Only to be used through TI provided API."]
pub type HfoscCoarseW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `HFOSC_MID` reader - Internal. Only to be used through TI provided API."]
pub type HfoscMidR = crate::FieldReader;
#[doc = "Field `HFOSC_MID` writer - Internal. Only to be used through TI provided API."]
pub type HfoscMidW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `HFOSC_MODE` reader - Internal. Only to be used through TI provided API."]
pub type HfoscModeR = crate::BitReader;
#[doc = "Field `HFOSC_MODE` writer - Internal. Only to be used through TI provided API."]
pub type HfoscModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AFOSC_COARSE` reader - Internal. Only to be used through TI provided API."]
pub type AfoscCoarseR = crate::FieldReader;
#[doc = "Field `AFOSC_COARSE` writer - Internal. Only to be used through TI provided API."]
pub type AfoscCoarseW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `AFOSC_MID` reader - Internal. Only to be used through TI provided API."]
pub type AfoscMidR = crate::FieldReader;
#[doc = "Field `AFOSC_MID` writer - Internal. Only to be used through TI provided API."]
pub type AfoscMidW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `AFOSC_MODE` reader - Internal. Only to be used through TI provided API."]
pub type AfoscModeR = crate::BitReader;
#[doc = "Field `AFOSC_MODE` writer - Internal. Only to be used through TI provided API."]
pub type AfoscModeW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosc_coarse(&self) -> HfoscCoarseR {
        HfoscCoarseR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosc_mid(&self) -> HfoscMidR {
        HfoscMidR::new(((self.bits >> 5) & 0x0f) as u8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosc_mode(&self) -> HfoscModeR {
        HfoscModeR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 16:20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn afosc_coarse(&self) -> AfoscCoarseR {
        AfoscCoarseR::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 21:24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn afosc_mid(&self) -> AfoscMidR {
        AfoscMidR::new(((self.bits >> 21) & 0x0f) as u8)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn afosc_mode(&self) -> AfoscModeR {
        AfoscModeR::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hfosc_coarse(&mut self) -> HfoscCoarseW<Trim0Spec> {
        HfoscCoarseW::new(self, 0)
    }
    #[doc = "Bits 5:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hfosc_mid(&mut self) -> HfoscMidW<Trim0Spec> {
        HfoscMidW::new(self, 5)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hfosc_mode(&mut self) -> HfoscModeW<Trim0Spec> {
        HfoscModeW::new(self, 9)
    }
    #[doc = "Bits 16:20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn afosc_coarse(&mut self) -> AfoscCoarseW<Trim0Spec> {
        AfoscCoarseW::new(self, 16)
    }
    #[doc = "Bits 21:24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn afosc_mid(&mut self) -> AfoscMidW<Trim0Spec> {
        AfoscMidW::new(self, 21)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn afosc_mode(&mut self) -> AfoscModeW<Trim0Spec> {
        AfoscModeW::new(self, 25)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trim0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trim0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Trim0Spec;
impl crate::RegisterSpec for Trim0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trim0::R`](R) reader structure"]
impl crate::Readable for Trim0Spec {}
#[doc = "`write(|w| ..)` method takes [`trim0::W`](W) writer structure"]
impl crate::Writable for Trim0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TRIM0 to value 0"]
impl crate::Resettable for Trim0Spec {
    const RESET_VALUE: u32 = 0;
}
