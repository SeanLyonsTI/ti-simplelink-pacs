#[doc = "Register `HFOSCCTL` reader"]
pub type R = crate::R<HfoscctlSpec>;
#[doc = "Register `HFOSCCTL` writer"]
pub type W = crate::W<HfoscctlSpec>;
#[doc = "Field `QUALBYP` reader - Internal. Only to be used through TI provided API."]
pub type QualbypR = crate::BitReader;
#[doc = "Field `QUALBYP` writer - Internal. Only to be used through TI provided API."]
pub type QualbypW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FORCEOFF` reader - Internal. Only to be used through TI provided API."]
pub type ForceoffR = crate::BitReader;
#[doc = "Field `FORCEOFF` writer - Internal. Only to be used through TI provided API."]
pub type ForceoffW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PW` writer - Internal. Only to be used through TI provided API."]
pub type PwW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn qualbyp(&self) -> QualbypR {
        QualbypR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn forceoff(&self) -> ForceoffR {
        ForceoffR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn qualbyp(&mut self) -> QualbypW<HfoscctlSpec> {
        QualbypW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn forceoff(&mut self) -> ForceoffW<HfoscctlSpec> {
        ForceoffW::new(self, 1)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pw(&mut self) -> PwW<HfoscctlSpec> {
        PwW::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfoscctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hfoscctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HfoscctlSpec;
impl crate::RegisterSpec for HfoscctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hfoscctl::R`](R) reader structure"]
impl crate::Readable for HfoscctlSpec {}
#[doc = "`write(|w| ..)` method takes [`hfoscctl::W`](W) writer structure"]
impl crate::Writable for HfoscctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets HFOSCCTL to value 0"]
impl crate::Resettable for HfoscctlSpec {
    const RESET_VALUE: u32 = 0;
}
