#[doc = "Register `TMUTE5` reader"]
pub type R = crate::R<Tmute5Spec>;
#[doc = "Register `TMUTE5` writer"]
pub type W = crate::W<Tmute5Spec>;
#[doc = "Field `GLDOISSET` writer - Internal. Only to be used through TI provided API."]
pub type GldoissetW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `GLDOISCLR` reader - Internal. Only to be used through TI provided API."]
pub type GldoisclrR = crate::FieldReader;
#[doc = "Field `GLDOISCLR` writer - Internal. Only to be used through TI provided API."]
pub type GldoisclrW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `DCDCDRVDS` reader - Internal. Only to be used through TI provided API."]
pub type DcdcdrvdsR = crate::FieldReader;
#[doc = "Field `DCDCDRVDS` writer - Internal. Only to be used through TI provided API."]
pub type DcdcdrvdsW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 5:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gldoisclr(&self) -> GldoisclrR {
        GldoisclrR::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dcdcdrvds(&self) -> DcdcdrvdsR {
        DcdcdrvdsR::new(((self.bits >> 10) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gldoisset(&mut self) -> GldoissetW<Tmute5Spec> {
        GldoissetW::new(self, 0)
    }
    #[doc = "Bits 5:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gldoisclr(&mut self) -> GldoisclrW<Tmute5Spec> {
        GldoisclrW::new(self, 5)
    }
    #[doc = "Bits 10:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dcdcdrvds(&mut self) -> DcdcdrvdsW<Tmute5Spec> {
        DcdcdrvdsW::new(self, 10)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tmute5::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tmute5::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Tmute5Spec;
impl crate::RegisterSpec for Tmute5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tmute5::R`](R) reader structure"]
impl crate::Readable for Tmute5Spec {}
#[doc = "`write(|w| ..)` method takes [`tmute5::W`](W) writer structure"]
impl crate::Writable for Tmute5Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TMUTE5 to value 0"]
impl crate::Resettable for Tmute5Spec {
    const RESET_VALUE: u32 = 0;
}
