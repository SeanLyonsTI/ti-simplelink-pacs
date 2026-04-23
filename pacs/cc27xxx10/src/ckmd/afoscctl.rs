#[doc = "Register `AFOSCCTL` reader"]
pub type R = crate::R<AfoscctlSpec>;
#[doc = "Register `AFOSCCTL` writer"]
pub type W = crate::W<AfoscctlSpec>;
#[doc = "Field `EN` reader - Enable AFOSC."]
pub type EnR = crate::BitReader;
#[doc = "Field `EN` writer - Enable AFOSC."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `QUALBYP` reader - Clock qualification bypass. AFOSC qualification will skip a fixed number of clock cycles to prevent glitches or frequency overshoots from reaching the system. Setting this bit will bypass the qualification. This bit can be locked in SYS0. If unlocked, it is password protected with PW."]
pub type QualbypR = crate::BitReader;
#[doc = "Field `QUALBYP` writer - Clock qualification bypass. AFOSC qualification will skip a fixed number of clock cycles to prevent glitches or frequency overshoots from reaching the system. Setting this bit will bypass the qualification. This bit can be locked in SYS0. If unlocked, it is password protected with PW."]
pub type QualbypW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AUTODIS` reader - If set, AFOSC can be disabled by PMCTL upon standby entry. EN bit will be overriden with a value 0 and user has to manually re-enable AFOSC."]
pub type AutodisR = crate::BitReader;
#[doc = "Field `AUTODIS` writer - If set, AFOSC can be disabled by PMCTL upon standby entry. EN bit will be overriden with a value 0 and user has to manually re-enable AFOSC."]
pub type AutodisW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PW` writer - Password protection for QUALBYP. Write this field to 0xA5 to accept writes to QUALBYP."]
pub type PwW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bit 0 - Enable AFOSC."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Clock qualification bypass. AFOSC qualification will skip a fixed number of clock cycles to prevent glitches or frequency overshoots from reaching the system. Setting this bit will bypass the qualification. This bit can be locked in SYS0. If unlocked, it is password protected with PW."]
    #[inline(always)]
    pub fn qualbyp(&self) -> QualbypR {
        QualbypR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - If set, AFOSC can be disabled by PMCTL upon standby entry. EN bit will be overriden with a value 0 and user has to manually re-enable AFOSC."]
    #[inline(always)]
    pub fn autodis(&self) -> AutodisR {
        AutodisR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enable AFOSC."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<AfoscctlSpec> {
        EnW::new(self, 0)
    }
    #[doc = "Bit 1 - Clock qualification bypass. AFOSC qualification will skip a fixed number of clock cycles to prevent glitches or frequency overshoots from reaching the system. Setting this bit will bypass the qualification. This bit can be locked in SYS0. If unlocked, it is password protected with PW."]
    #[inline(always)]
    #[must_use]
    pub fn qualbyp(&mut self) -> QualbypW<AfoscctlSpec> {
        QualbypW::new(self, 1)
    }
    #[doc = "Bit 2 - If set, AFOSC can be disabled by PMCTL upon standby entry. EN bit will be overriden with a value 0 and user has to manually re-enable AFOSC."]
    #[inline(always)]
    #[must_use]
    pub fn autodis(&mut self) -> AutodisW<AfoscctlSpec> {
        AutodisW::new(self, 2)
    }
    #[doc = "Bits 24:31 - Password protection for QUALBYP. Write this field to 0xA5 to accept writes to QUALBYP."]
    #[inline(always)]
    #[must_use]
    pub fn pw(&mut self) -> PwW<AfoscctlSpec> {
        PwW::new(self, 24)
    }
}
#[doc = "Audio frequency oscillator control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`afoscctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`afoscctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AfoscctlSpec;
impl crate::RegisterSpec for AfoscctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`afoscctl::R`](R) reader structure"]
impl crate::Readable for AfoscctlSpec {}
#[doc = "`write(|w| ..)` method takes [`afoscctl::W`](W) writer structure"]
impl crate::Writable for AfoscctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets AFOSCCTL to value 0"]
impl crate::Resettable for AfoscctlSpec {
    const RESET_VALUE: u32 = 0;
}
