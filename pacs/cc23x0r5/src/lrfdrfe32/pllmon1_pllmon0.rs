#[doc = "Register `PLLMON1_PLLMON0` reader"]
pub type R = crate::R<Pllmon1Pllmon0Spec>;
#[doc = "Register `PLLMON1_PLLMON0` writer"]
pub type W = crate::W<Pllmon1Pllmon0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fcthr {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Allones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Fcthr> for u8 {
    #[inline(always)]
    fn from(variant: Fcthr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Fcthr {
    type Ux = u8;
}
impl crate::IsEnum for Fcthr {}
#[doc = "Field `FCTHR` reader - Internal. Only to be used through TI provided API."]
pub type FcthrR = crate::FieldReader<Fcthr>;
impl FcthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Fcthr> {
        match self.bits {
            127 => Some(Fcthr::Allones),
            0 => Some(Fcthr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Fcthr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Fcthr::Allzeros
    }
}
#[doc = "Field `FCTHR` writer - Internal. Only to be used through TI provided API."]
pub type FcthrW<'a, REG> = crate::FieldWriter<'a, REG, 7, Fcthr>;
impl<'a, REG> FcthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Fcthr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Fcthr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phelolthr {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Phelolthr> for u8 {
    #[inline(always)]
    fn from(variant: Phelolthr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Phelolthr {
    type Ux = u8;
}
impl crate::IsEnum for Phelolthr {}
#[doc = "Field `PHELOLTHR` reader - Internal. Only to be used through TI provided API."]
pub type PhelolthrR = crate::FieldReader<Phelolthr>;
impl PhelolthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Phelolthr> {
        match self.bits {
            63 => Some(Phelolthr::Allones),
            0 => Some(Phelolthr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Phelolthr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Phelolthr::Allzeros
    }
}
#[doc = "Field `PHELOLTHR` writer - Internal. Only to be used through TI provided API."]
pub type PhelolthrW<'a, REG> = crate::FieldWriter<'a, REG, 6, Phelolthr>;
impl<'a, REG> PhelolthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Phelolthr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Phelolthr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phelolcnt {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Refclk128Per = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Refclk64Per = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Refclk32Per = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Refclk16Per = 0,
}
impl From<Phelolcnt> for u8 {
    #[inline(always)]
    fn from(variant: Phelolcnt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Phelolcnt {
    type Ux = u8;
}
impl crate::IsEnum for Phelolcnt {}
#[doc = "Field `PHELOLCNT` reader - Internal. Only to be used through TI provided API."]
pub type PhelolcntR = crate::FieldReader<Phelolcnt>;
impl PhelolcntR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Phelolcnt {
        match self.bits {
            3 => Phelolcnt::Refclk128Per,
            2 => Phelolcnt::Refclk64Per,
            1 => Phelolcnt::Refclk32Per,
            0 => Phelolcnt::Refclk16Per,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_refclk_128_per(&self) -> bool {
        *self == Phelolcnt::Refclk128Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_refclk_64_per(&self) -> bool {
        *self == Phelolcnt::Refclk64Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_refclk_32_per(&self) -> bool {
        *self == Phelolcnt::Refclk32Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_refclk_16_per(&self) -> bool {
        *self == Phelolcnt::Refclk16Per
    }
}
#[doc = "Field `PHELOLCNT` writer - Internal. Only to be used through TI provided API."]
pub type PhelolcntW<'a, REG> = crate::FieldWriter<'a, REG, 2, Phelolcnt, crate::Safe>;
impl<'a, REG> PhelolcntW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refclk_128_per(self) -> &'a mut crate::W<REG> {
        self.variant(Phelolcnt::Refclk128Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refclk_64_per(self) -> &'a mut crate::W<REG> {
        self.variant(Phelolcnt::Refclk64Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refclk_32_per(self) -> &'a mut crate::W<REG> {
        self.variant(Phelolcnt::Refclk32Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refclk_16_per(self) -> &'a mut crate::W<REG> {
        self.variant(Phelolcnt::Refclk16Per)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phelockthr {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Phelockthr> for u8 {
    #[inline(always)]
    fn from(variant: Phelockthr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Phelockthr {
    type Ux = u8;
}
impl crate::IsEnum for Phelockthr {}
#[doc = "Field `PHELOCKTHR` reader - Internal. Only to be used through TI provided API."]
pub type PhelockthrR = crate::FieldReader<Phelockthr>;
impl PhelockthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Phelockthr> {
        match self.bits {
            255 => Some(Phelockthr::Allones),
            0 => Some(Phelockthr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Phelockthr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Phelockthr::Allzeros
    }
}
#[doc = "Field `PHELOCKTHR` writer - Internal. Only to be used through TI provided API."]
pub type PhelockthrW<'a, REG> = crate::FieldWriter<'a, REG, 8, Phelockthr>;
impl<'a, REG> PhelockthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Phelockthr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Phelockthr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phelockcnt {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Phelockcnt> for u8 {
    #[inline(always)]
    fn from(variant: Phelockcnt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Phelockcnt {
    type Ux = u8;
}
impl crate::IsEnum for Phelockcnt {}
#[doc = "Field `PHELOCKCNT` reader - Internal. Only to be used through TI provided API."]
pub type PhelockcntR = crate::FieldReader<Phelockcnt>;
impl PhelockcntR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Phelockcnt> {
        match self.bits {
            31 => Some(Phelockcnt::Allones),
            0 => Some(Phelockcnt::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Phelockcnt::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Phelockcnt::Allzeros
    }
}
#[doc = "Field `PHELOCKCNT` writer - Internal. Only to be used through TI provided API."]
pub type PhelockcntW<'a, REG> = crate::FieldWriter<'a, REG, 5, Phelockcnt>;
impl<'a, REG> PhelockcntW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Phelockcnt::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Phelockcnt::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fcthr(&self) -> FcthrR {
        FcthrR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phelolthr(&self) -> PhelolthrR {
        PhelolthrR::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phelolcnt(&self) -> PhelolcntR {
        PhelolcntR::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phelockthr(&self) -> PhelockthrR {
        PhelockthrR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phelockcnt(&self) -> PhelockcntR {
        PhelockcntR::new(((self.bits >> 24) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fcthr(&mut self) -> FcthrW<Pllmon1Pllmon0Spec> {
        FcthrW::new(self, 0)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phelolthr(&mut self) -> PhelolthrW<Pllmon1Pllmon0Spec> {
        PhelolthrW::new(self, 8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phelolcnt(&mut self) -> PhelolcntW<Pllmon1Pllmon0Spec> {
        PhelolcntW::new(self, 14)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phelockthr(&mut self) -> PhelockthrW<Pllmon1Pllmon0Spec> {
        PhelockthrW::new(self, 16)
    }
    #[doc = "Bits 24:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phelockcnt(&mut self) -> PhelockcntW<Pllmon1Pllmon0Spec> {
        PhelockcntW::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllmon1_pllmon0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllmon1_pllmon0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pllmon1Pllmon0Spec;
impl crate::RegisterSpec for Pllmon1Pllmon0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pllmon1_pllmon0::R`](R) reader structure"]
impl crate::Readable for Pllmon1Pllmon0Spec {}
#[doc = "`write(|w| ..)` method takes [`pllmon1_pllmon0::W`](W) writer structure"]
impl crate::Writable for Pllmon1Pllmon0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PLLMON1_PLLMON0 to value 0"]
impl crate::Resettable for Pllmon1Pllmon0Spec {
    const RESET_VALUE: u32 = 0;
}
