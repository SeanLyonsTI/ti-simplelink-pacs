#[doc = "Register `BANDGAPCTL` reader"]
pub type R = crate::R<BandgapctlSpec>;
#[doc = "Register `BANDGAPCTL` writer"]
pub type W = crate::W<BandgapctlSpec>;
#[doc = "Field `REFEN` reader - Internal. Only to be used through TI provided API."]
pub type RefenR = crate::BitReader;
#[doc = "Field `REFEN` writer - Internal. Only to be used through TI provided API."]
pub type RefenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `VDDRREFEN` reader - Internal. Only to be used through TI provided API."]
pub type VddrrefenR = crate::BitReader;
#[doc = "Field `VDDRREFEN` writer - Internal. Only to be used through TI provided API."]
pub type VddrrefenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `VBGAPREFEN` reader - Internal. Only to be used through TI provided API."]
pub type VbgaprefenR = crate::BitReader;
#[doc = "Field `VBGAPREFEN` writer - Internal. Only to be used through TI provided API."]
pub type VbgaprefenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `VBGAPBYP` reader - Internal. Only to be used through TI provided API."]
pub type VbgapbypR = crate::BitReader;
#[doc = "Field `VBGAPBYP` writer - Internal. Only to be used through TI provided API."]
pub type VbgapbypW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BGOVR` reader - Internal. Only to be used through TI provided API."]
pub type BgovrR = crate::BitReader;
#[doc = "Field `BGOVR` writer - Internal. Only to be used through TI provided API."]
pub type BgovrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refen(&self) -> RefenR {
        RefenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vddrrefen(&self) -> VddrrefenR {
        VddrrefenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vbgaprefen(&self) -> VbgaprefenR {
        VbgaprefenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vbgapbyp(&self) -> VbgapbypR {
        VbgapbypR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bgovr(&self) -> BgovrR {
        BgovrR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn refen(&mut self) -> RefenW<BandgapctlSpec> {
        RefenW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vddrrefen(&mut self) -> VddrrefenW<BandgapctlSpec> {
        VddrrefenW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vbgaprefen(&mut self) -> VbgaprefenW<BandgapctlSpec> {
        VbgaprefenW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vbgapbyp(&mut self) -> VbgapbypW<BandgapctlSpec> {
        VbgapbypW::new(self, 3)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bgovr(&mut self) -> BgovrW<BandgapctlSpec> {
        BgovrW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`bandgapctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`bandgapctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BandgapctlSpec;
impl crate::RegisterSpec for BandgapctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bandgapctl::R`](R) reader structure"]
impl crate::Readable for BandgapctlSpec {}
#[doc = "`write(|w| ..)` method takes [`bandgapctl::W`](W) writer structure"]
impl crate::Writable for BandgapctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets BANDGAPCTL to value 0"]
impl crate::Resettable for BandgapctlSpec {
    const RESET_VALUE: u32 = 0;
}
