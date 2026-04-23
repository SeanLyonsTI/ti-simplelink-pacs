#[doc = "Register `TRIM1` reader"]
pub type R = crate::R<Trim1Spec>;
#[doc = "Register `TRIM1` writer"]
pub type W = crate::W<Trim1Spec>;
#[doc = "Field `LFOSC_CAP` reader - Internal. Only to be used through TI provided API."]
pub type LfoscCapR = crate::FieldReader;
#[doc = "Field `LFOSC_CAP` writer - Internal. Only to be used through TI provided API."]
pub type LfoscCapW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `NABIAS_RES` reader - Internal. Only to be used through TI provided API."]
pub type NabiasResR = crate::FieldReader;
#[doc = "Field `NABIAS_RES` writer - Internal. Only to be used through TI provided API."]
pub type NabiasResW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `NABIAS_LFOSC` reader - Internal. Only to be used through TI provided API."]
pub type NabiasLfoscR = crate::BitReader;
#[doc = "Field `NABIAS_LFOSC` writer - Internal. Only to be used through TI provided API."]
pub type NabiasLfoscW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LFDLY` reader - Internal. Only to be used through TI provided API."]
pub type LfdlyR = crate::FieldReader;
#[doc = "Field `LFDLY` writer - Internal. Only to be used through TI provided API."]
pub type LfdlyW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `LDOFB` reader - Internal. Only to be used through TI provided API."]
pub type LdofbR = crate::FieldReader;
#[doc = "Field `LDOFB` writer - Internal. Only to be used through TI provided API."]
pub type LdofbW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `LDOBW` reader - Internal. Only to be used through TI provided API."]
pub type LdobwR = crate::FieldReader;
#[doc = "Field `LDOBW` writer - Internal. Only to be used through TI provided API."]
pub type LdobwW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `NABIAS_UDIGLDO` reader - Internal. Only to be used through TI provided API."]
pub type NabiasUdigldoR = crate::BitReader;
#[doc = "Field `NABIAS_UDIGLDO` writer - Internal. Only to be used through TI provided API."]
pub type NabiasUdigldoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PEAKIBIAS` reader - Internal. Only to be used through TI provided API."]
pub type PeakibiasR = crate::FieldReader;
#[doc = "Field `PEAKIBIAS` writer - Internal. Only to be used through TI provided API."]
pub type PeakibiasW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `HFXTSLICER` reader - Internal. Only to be used through TI provided API."]
pub type HfxtslicerR = crate::FieldReader;
#[doc = "Field `HFXTSLICER` writer - Internal. Only to be used through TI provided API."]
pub type HfxtslicerW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfosc_cap(&self) -> LfoscCapR {
        LfoscCapR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nabias_res(&self) -> NabiasResR {
        NabiasResR::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nabias_lfosc(&self) -> NabiasLfoscR {
        NabiasLfoscR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfdly(&self) -> LfdlyR {
        LfdlyR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldofb(&self) -> LdofbR {
        LdofbR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldobw(&self) -> LdobwR {
        LdobwR::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nabias_udigldo(&self) -> NabiasUdigldoR {
        NabiasUdigldoR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peakibias(&self) -> PeakibiasR {
        PeakibiasR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfxtslicer(&self) -> HfxtslicerR {
        HfxtslicerR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lfosc_cap(&mut self) -> LfoscCapW<Trim1Spec> {
        LfoscCapW::new(self, 0)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn nabias_res(&mut self) -> NabiasResW<Trim1Spec> {
        NabiasResW::new(self, 8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn nabias_lfosc(&mut self) -> NabiasLfoscW<Trim1Spec> {
        NabiasLfoscW::new(self, 15)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lfdly(&mut self) -> LfdlyW<Trim1Spec> {
        LfdlyW::new(self, 16)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ldofb(&mut self) -> LdofbW<Trim1Spec> {
        LdofbW::new(self, 20)
    }
    #[doc = "Bits 24:26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ldobw(&mut self) -> LdobwW<Trim1Spec> {
        LdobwW::new(self, 24)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn nabias_udigldo(&mut self) -> NabiasUdigldoW<Trim1Spec> {
        NabiasUdigldoW::new(self, 27)
    }
    #[doc = "Bits 28:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn peakibias(&mut self) -> PeakibiasW<Trim1Spec> {
        PeakibiasW::new(self, 28)
    }
    #[doc = "Bits 30:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hfxtslicer(&mut self) -> HfxtslicerW<Trim1Spec> {
        HfxtslicerW::new(self, 30)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trim1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`trim1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Trim1Spec;
impl crate::RegisterSpec for Trim1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trim1::R`](R) reader structure"]
impl crate::Readable for Trim1Spec {}
#[doc = "`write(|w| ..)` method takes [`trim1::W`](W) writer structure"]
impl crate::Writable for Trim1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TRIM1 to value 0x086f_9439"]
impl crate::Resettable for Trim1Spec {
    const RESET_VALUE: u32 = 0x086f_9439;
}
