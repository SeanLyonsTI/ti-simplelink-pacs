#[doc = "Register `SPARE0_DEMC1BE2` reader"]
pub type R = crate::R<Spare0Demc1be2Spec>;
#[doc = "Register `SPARE0_DEMC1BE2` writer"]
pub type W = crate::W<Spare0Demc1be2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Thresholdc {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Thresholdc> for u8 {
    #[inline(always)]
    fn from(variant: Thresholdc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Thresholdc {
    type Ux = u8;
}
impl crate::IsEnum for Thresholdc {}
#[doc = "Field `THRESHOLDC` reader - Internal. Only to be used through TI provided API."]
pub type ThresholdcR = crate::FieldReader<Thresholdc>;
impl ThresholdcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Thresholdc> {
        match self.bits {
            255 => Some(Thresholdc::Allones),
            0 => Some(Thresholdc::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Thresholdc::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Thresholdc::Allzeros
    }
}
#[doc = "Field `THRESHOLDC` writer - Internal. Only to be used through TI provided API."]
pub type ThresholdcW<'a, REG> = crate::FieldWriter<'a, REG, 8, Thresholdc>;
impl<'a, REG> ThresholdcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Thresholdc::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Thresholdc::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Peakconf {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bestab = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Best = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Thresh = 0,
}
impl From<Peakconf> for u8 {
    #[inline(always)]
    fn from(variant: Peakconf) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Peakconf {
    type Ux = u8;
}
impl crate::IsEnum for Peakconf {}
#[doc = "Field `PEAKCONF` reader - Internal. Only to be used through TI provided API."]
pub type PeakconfR = crate::FieldReader<Peakconf>;
impl PeakconfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Peakconf> {
        match self.bits {
            2 => Some(Peakconf::Bestab),
            1 => Some(Peakconf::Best),
            0 => Some(Peakconf::Thresh),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bestab(&self) -> bool {
        *self == Peakconf::Bestab
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_best(&self) -> bool {
        *self == Peakconf::Best
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_thresh(&self) -> bool {
        *self == Peakconf::Thresh
    }
}
#[doc = "Field `PEAKCONF` writer - Internal. Only to be used through TI provided API."]
pub type PeakconfW<'a, REG> = crate::FieldWriter<'a, REG, 2, Peakconf>;
impl<'a, REG> PeakconfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bestab(self) -> &'a mut crate::W<REG> {
        self.variant(Peakconf::Bestab)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn best(self) -> &'a mut crate::W<REG> {
        self.variant(Peakconf::Best)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresh(self) -> &'a mut crate::W<REG> {
        self.variant(Peakconf::Thresh)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parloadconf {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Atod = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Atob = 0,
}
impl From<Parloadconf> for bool {
    #[inline(always)]
    fn from(variant: Parloadconf) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PARLOADCONF` reader - Internal. Only to be used through TI provided API."]
pub type ParloadconfR = crate::BitReader<Parloadconf>;
impl ParloadconfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Parloadconf {
        match self.bits {
            true => Parloadconf::Atod,
            false => Parloadconf::Atob,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_atod(&self) -> bool {
        *self == Parloadconf::Atod
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_atob(&self) -> bool {
        *self == Parloadconf::Atob
    }
}
#[doc = "Field `PARLOADCONF` writer - Internal. Only to be used through TI provided API."]
pub type ParloadconfW<'a, REG> = crate::BitWriter<'a, REG, Parloadconf>;
impl<'a, REG> ParloadconfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atod(self) -> &'a mut crate::W<REG> {
        self.variant(Parloadconf::Atod)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atob(self) -> &'a mut crate::W<REG> {
        self.variant(Parloadconf::Atob)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u16 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u16;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            65535 => Some(Val::Allones),
            0 => Some(Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Val::Allzeros
    }
}
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresholdc(&self) -> ThresholdcR {
        ThresholdcR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peakconf(&self) -> PeakconfR {
        PeakconfR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn parloadconf(&self) -> ParloadconfR {
        ParloadconfR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn thresholdc(&mut self) -> ThresholdcW<Spare0Demc1be2Spec> {
        ThresholdcW::new(self, 0)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn peakconf(&mut self) -> PeakconfW<Spare0Demc1be2Spec> {
        PeakconfW::new(self, 8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn parloadconf(&mut self) -> ParloadconfW<Spare0Demc1be2Spec> {
        ParloadconfW::new(self, 10)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<Spare0Demc1be2Spec> {
        ValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`spare0_demc1be2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`spare0_demc1be2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Spare0Demc1be2Spec;
impl crate::RegisterSpec for Spare0Demc1be2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`spare0_demc1be2::R`](R) reader structure"]
impl crate::Readable for Spare0Demc1be2Spec {}
#[doc = "`write(|w| ..)` method takes [`spare0_demc1be2::W`](W) writer structure"]
impl crate::Writable for Spare0Demc1be2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SPARE0_DEMC1BE2 to value 0"]
impl crate::Resettable for Spare0Demc1be2Spec {
    const RESET_VALUE: u32 = 0;
}
