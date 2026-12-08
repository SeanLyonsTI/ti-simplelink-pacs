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
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clksvtovr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hfxt = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Hfosc = 0,
}
impl From<Clksvtovr> for bool {
    #[inline(always)]
    fn from(variant: Clksvtovr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLKSVTOVR` reader - Internal. Only to be used through TI provided API."]
pub type ClksvtovrR = crate::BitReader<Clksvtovr>;
impl ClksvtovrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clksvtovr {
        match self.bits {
            true => Clksvtovr::Hfxt,
            false => Clksvtovr::Hfosc,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfxt(&self) -> bool {
        *self == Clksvtovr::Hfxt
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfosc(&self) -> bool {
        *self == Clksvtovr::Hfosc
    }
}
#[doc = "Field `CLKSVTOVR` writer - Internal. Only to be used through TI provided API."]
pub type ClksvtovrW<'a, REG> = crate::BitWriter<'a, REG, Clksvtovr>;
impl<'a, REG> ClksvtovrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfxt(self) -> &'a mut crate::W<REG> {
        self.variant(Clksvtovr::Hfxt)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosc(self) -> &'a mut crate::W<REG> {
        self.variant(Clksvtovr::Hfosc)
    }
}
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
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clksvtovr(&self) -> ClksvtovrR {
        ClksvtovrR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn qualbyp(&mut self) -> QualbypW<'_, HfoscctlSpec> {
        QualbypW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn forceoff(&mut self) -> ForceoffW<'_, HfoscctlSpec> {
        ForceoffW::new(self, 1)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clksvtovr(&mut self) -> ClksvtovrW<'_, HfoscctlSpec> {
        ClksvtovrW::new(self, 8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pw(&mut self) -> PwW<'_, HfoscctlSpec> {
        PwW::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`hfoscctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hfoscctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HfoscctlSpec;
impl crate::RegisterSpec for HfoscctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hfoscctl::R`](R) reader structure"]
impl crate::Readable for HfoscctlSpec {}
#[doc = "`write(|w| ..)` method takes [`hfoscctl::W`](W) writer structure"]
impl crate::Writable for HfoscctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets HFOSCCTL to value 0"]
impl crate::Resettable for HfoscctlSpec {}
