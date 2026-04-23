#[doc = "Register `LDOCTL` reader"]
pub type R = crate::R<LdoctlSpec>;
#[doc = "Register `LDOCTL` writer"]
pub type W = crate::W<LdoctlSpec>;
#[doc = "Field `EN` reader - Internal. Only to be used through TI provided API."]
pub type EnR = crate::BitReader;
#[doc = "Field `EN` writer - Internal. Only to be used through TI provided API."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BYPASS` reader - Internal. Only to be used through TI provided API."]
pub type BypassR = crate::BitReader;
#[doc = "Field `BYPASS` writer - Internal. Only to be used through TI provided API."]
pub type BypassW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `START` reader - Internal. Only to be used through TI provided API."]
pub type StartR = crate::BitReader;
#[doc = "Field `START` writer - Internal. Only to be used through TI provided API."]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `STARTCTL` reader - Internal. Only to be used through TI provided API."]
pub type StartctlR = crate::BitReader;
#[doc = "Field `STARTCTL` writer - Internal. Only to be used through TI provided API."]
pub type StartctlW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HFXTLVLEN` reader - Internal. Only to be used through TI provided API."]
pub type HfxtlvlenR = crate::BitReader;
#[doc = "Field `HFXTLVLEN` writer - Internal. Only to be used through TI provided API."]
pub type HfxtlvlenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWOVR` reader - Internal. Only to be used through TI provided API."]
pub type SwovrR = crate::BitReader;
#[doc = "Field `SWOVR` writer - Internal. Only to be used through TI provided API."]
pub type SwovrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bypass(&self) -> BypassR {
        BypassR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn start(&self) -> StartR {
        StartR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn startctl(&self) -> StartctlR {
        StartctlR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfxtlvlen(&self) -> HfxtlvlenR {
        HfxtlvlenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swovr(&self) -> SwovrR {
        SwovrR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<LdoctlSpec> {
        EnW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bypass(&mut self) -> BypassW<LdoctlSpec> {
        BypassW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn start(&mut self) -> StartW<LdoctlSpec> {
        StartW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn startctl(&mut self) -> StartctlW<LdoctlSpec> {
        StartctlW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hfxtlvlen(&mut self) -> HfxtlvlenW<LdoctlSpec> {
        HfxtlvlenW::new(self, 4)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swovr(&mut self) -> SwovrW<LdoctlSpec> {
        SwovrW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ldoctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ldoctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LdoctlSpec;
impl crate::RegisterSpec for LdoctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ldoctl::R`](R) reader structure"]
impl crate::Readable for LdoctlSpec {}
#[doc = "`write(|w| ..)` method takes [`ldoctl::W`](W) writer structure"]
impl crate::Writable for LdoctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LDOCTL to value 0"]
impl crate::Resettable for LdoctlSpec {
    const RESET_VALUE: u32 = 0;
}
