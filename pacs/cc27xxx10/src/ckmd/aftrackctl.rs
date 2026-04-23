#[doc = "Register `AFTRACKCTL` reader"]
pub type R = crate::R<AftrackctlSpec>;
#[doc = "Register `AFTRACKCTL` writer"]
pub type W = crate::W<AftrackctlSpec>;
#[doc = "Ratio. Ratio format is 0b.30b\n\nValue on reset: 161061274"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Ratio {
    #[doc = "163100024: `1001101110001011010101111000`"]
    _79mhz = 163100024,
    #[doc = "161061274: `1001100110011001100110011010`"]
    _80mhz = 161061274,
    #[doc = "149824441: `1000111011100010001110111001`"]
    _86mhz = 149824441,
    #[doc = "142708908: `1000100000011001000010101100`"]
    _90p288mhz = 142708908,
    #[doc = "131478591: `111110101100011010000111111`"]
    _98mhz = 131478591,
}
impl From<Ratio> for u32 {
    #[inline(always)]
    fn from(variant: Ratio) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ratio {
    type Ux = u32;
}
impl crate::IsEnum for Ratio {}
#[doc = "Field `RATIO` reader - Ratio. Ratio format is 0b.30b"]
pub type RatioR = crate::FieldReader<Ratio>;
impl RatioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ratio> {
        match self.bits {
            163100024 => Some(Ratio::_79mhz),
            161061274 => Some(Ratio::_80mhz),
            149824441 => Some(Ratio::_86mhz),
            142708908 => Some(Ratio::_90p288mhz),
            131478591 => Some(Ratio::_98mhz),
            _ => None,
        }
    }
    #[doc = "`1001101110001011010101111000`"]
    #[inline(always)]
    pub fn is_79mhz(&self) -> bool {
        *self == Ratio::_79mhz
    }
    #[doc = "`1001100110011001100110011010`"]
    #[inline(always)]
    pub fn is_80mhz(&self) -> bool {
        *self == Ratio::_80mhz
    }
    #[doc = "`1000111011100010001110111001`"]
    #[inline(always)]
    pub fn is_86mhz(&self) -> bool {
        *self == Ratio::_86mhz
    }
    #[doc = "`1000100000011001000010101100`"]
    #[inline(always)]
    pub fn is_90p288mhz(&self) -> bool {
        *self == Ratio::_90p288mhz
    }
    #[doc = "`111110101100011010000111111`"]
    #[inline(always)]
    pub fn is_98mhz(&self) -> bool {
        *self == Ratio::_98mhz
    }
}
#[doc = "Field `RATIO` writer - Ratio. Ratio format is 0b.30b"]
pub type RatioW<'a, REG> = crate::FieldWriter<'a, REG, 30, Ratio>;
impl<'a, REG> RatioW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u32>,
{
    #[doc = "`1001101110001011010101111000`"]
    #[inline(always)]
    pub fn _79mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::_79mhz)
    }
    #[doc = "`1001100110011001100110011010`"]
    #[inline(always)]
    pub fn _80mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::_80mhz)
    }
    #[doc = "`1000111011100010001110111001`"]
    #[inline(always)]
    pub fn _86mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::_86mhz)
    }
    #[doc = "`1000100000011001000010101100`"]
    #[inline(always)]
    pub fn _90p288mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::_90p288mhz)
    }
    #[doc = "`111110101100011010000111111`"]
    #[inline(always)]
    pub fn _98mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::_98mhz)
    }
}
#[doc = "Field `DSMBYP` reader - Bypass Delta-Sigma-Modulation of fine trim."]
pub type DsmbypR = crate::BitReader;
#[doc = "Field `DSMBYP` writer - Bypass Delta-Sigma-Modulation of fine trim."]
pub type DsmbypW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EN` reader - Enable tracking loop."]
pub type EnR = crate::BitReader;
#[doc = "Field `EN` writer - Enable tracking loop."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:29 - Ratio. Ratio format is 0b.30b"]
    #[inline(always)]
    pub fn ratio(&self) -> RatioR {
        RatioR::new(self.bits & 0x3fff_ffff)
    }
    #[doc = "Bit 30 - Bypass Delta-Sigma-Modulation of fine trim."]
    #[inline(always)]
    pub fn dsmbyp(&self) -> DsmbypR {
        DsmbypR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Enable tracking loop."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:29 - Ratio. Ratio format is 0b.30b"]
    #[inline(always)]
    #[must_use]
    pub fn ratio(&mut self) -> RatioW<AftrackctlSpec> {
        RatioW::new(self, 0)
    }
    #[doc = "Bit 30 - Bypass Delta-Sigma-Modulation of fine trim."]
    #[inline(always)]
    #[must_use]
    pub fn dsmbyp(&mut self) -> DsmbypW<AftrackctlSpec> {
        DsmbypW::new(self, 30)
    }
    #[doc = "Bit 31 - Enable tracking loop."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<AftrackctlSpec> {
        EnW::new(self, 31)
    }
}
#[doc = "Audio frequency tracking loop control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`aftrackctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`aftrackctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AftrackctlSpec;
impl crate::RegisterSpec for AftrackctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aftrackctl::R`](R) reader structure"]
impl crate::Readable for AftrackctlSpec {}
#[doc = "`write(|w| ..)` method takes [`aftrackctl::W`](W) writer structure"]
impl crate::Writable for AftrackctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets AFTRACKCTL to value 0x0999_999a"]
impl crate::Resettable for AftrackctlSpec {
    const RESET_VALUE: u32 = 0x0999_999a;
}
