#[doc = "Register `SAU_RLAR` reader"]
pub type R = crate::R<SauRlarSpec>;
#[doc = "Register `SAU_RLAR` writer"]
pub type W = crate::W<SauRlarSpec>;
#[doc = "Field `ENABLE` reader - SAU region enable"]
pub type EnableR = crate::BitReader;
#[doc = "Field `ENABLE` writer - SAU region enable"]
pub type EnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `NSC` reader - Controls whether Non-secure state is permitted to execute an SG instruction from this region"]
pub type NscR = crate::BitReader;
#[doc = "Field `NSC` writer - Controls whether Non-secure state is permitted to execute an SG instruction from this region"]
pub type NscW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader;
#[doc = "Field `LADDR` reader - Holds bits \\[31:5\\]
of the limit address for the selected SAU region"]
pub type LaddrR = crate::FieldReader<u32>;
#[doc = "Field `LADDR` writer - Holds bits \\[31:5\\]
of the limit address for the selected SAU region"]
pub type LaddrW<'a, REG> = crate::FieldWriter<'a, REG, 27, u32>;
impl R {
    #[doc = "Bit 0 - SAU region enable"]
    #[inline(always)]
    pub fn enable(&self) -> EnableR {
        EnableR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Controls whether Non-secure state is permitted to execute an SG instruction from this region"]
    #[inline(always)]
    pub fn nsc(&self) -> NscR {
        NscR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bits 5:31 - Holds bits \\[31:5\\]
of the limit address for the selected SAU region"]
    #[inline(always)]
    pub fn laddr(&self) -> LaddrR {
        LaddrR::new((self.bits >> 5) & 0x07ff_ffff)
    }
}
impl W {
    #[doc = "Bit 0 - SAU region enable"]
    #[inline(always)]
    #[must_use]
    pub fn enable(&mut self) -> EnableW<SauRlarSpec> {
        EnableW::new(self, 0)
    }
    #[doc = "Bit 1 - Controls whether Non-secure state is permitted to execute an SG instruction from this region"]
    #[inline(always)]
    #[must_use]
    pub fn nsc(&mut self) -> NscW<SauRlarSpec> {
        NscW::new(self, 1)
    }
    #[doc = "Bits 5:31 - Holds bits \\[31:5\\]
of the limit address for the selected SAU region"]
    #[inline(always)]
    #[must_use]
    pub fn laddr(&mut self) -> LaddrW<SauRlarSpec> {
        LaddrW::new(self, 5)
    }
}
#[doc = "Provides indirect read and write access to the limit address of the currently selected SAU region\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sau_rlar::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sau_rlar::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SauRlarSpec;
impl crate::RegisterSpec for SauRlarSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sau_rlar::R`](R) reader structure"]
impl crate::Readable for SauRlarSpec {}
#[doc = "`write(|w| ..)` method takes [`sau_rlar::W`](W) writer structure"]
impl crate::Writable for SauRlarSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SAU_RLAR to value 0"]
impl crate::Resettable for SauRlarSpec {
    const RESET_VALUE: u32 = 0;
}
