#[doc = "Register `LF1_LF0` reader"]
pub type R = crate::R<Lf1Lf0Spec>;
#[doc = "Register `LF1_LF0` writer"]
pub type W = crate::W<Lf1Lf0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Ki {
    #[doc = "4095: Internal. Only to be used through TI provided API."]
    Allones = 4095,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Ki> for u16 {
    #[inline(always)]
    fn from(variant: Ki) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ki {
    type Ux = u16;
}
impl crate::IsEnum for Ki {}
#[doc = "Field `KI` reader - Internal. Only to be used through TI provided API."]
pub type KiR = crate::FieldReader<Ki>;
impl KiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ki> {
        match self.bits {
            4095 => Some(Ki::Allones),
            0 => Some(Ki::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Ki::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Ki::Allzeros
    }
}
#[doc = "Field `KI` writer - Internal. Only to be used through TI provided API."]
pub type KiW<'a, REG> = crate::FieldWriter<'a, REG, 12, Ki>;
impl<'a, REG> KiW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Ki::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ki::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kiprec {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    High = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Low = 0,
}
impl From<Kiprec> for bool {
    #[inline(always)]
    fn from(variant: Kiprec) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `KIPREC` reader - Internal. Only to be used through TI provided API."]
pub type KiprecR = crate::BitReader<Kiprec>;
impl KiprecR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Kiprec {
        match self.bits {
            true => Kiprec::High,
            false => Kiprec::Low,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == Kiprec::High
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == Kiprec::Low
    }
}
#[doc = "Field `KIPREC` writer - Internal. Only to be used through TI provided API."]
pub type KiprecW<'a, REG> = crate::BitWriter<'a, REG, Kiprec>;
impl<'a, REG> KiprecW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn high(self) -> &'a mut crate::W<REG> {
        self.variant(Kiprec::High)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn low(self) -> &'a mut crate::W<REG> {
        self.variant(Kiprec::Low)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Kp {
    #[doc = "16383: Internal. Only to be used through TI provided API."]
    Allones = 16383,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Kp> for u16 {
    #[inline(always)]
    fn from(variant: Kp) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Kp {
    type Ux = u16;
}
impl crate::IsEnum for Kp {}
#[doc = "Field `KP` reader - Internal. Only to be used through TI provided API."]
pub type KpR = crate::FieldReader<Kp>;
impl KpR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Kp> {
        match self.bits {
            16383 => Some(Kp::Allones),
            0 => Some(Kp::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Kp::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Kp::Allzeros
    }
}
#[doc = "Field `KP` writer - Internal. Only to be used through TI provided API."]
pub type KpW<'a, REG> = crate::FieldWriter<'a, REG, 14, Kp>;
impl<'a, REG> KpW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Kp::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Kp::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ki(&self) -> KiR {
        KiR::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn kiprec(&self) -> KiprecR {
        KiprecR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 16:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn kp(&self) -> KpR {
        KpR::new(((self.bits >> 16) & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ki(&mut self) -> KiW<Lf1Lf0Spec> {
        KiW::new(self, 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn kiprec(&mut self) -> KiprecW<Lf1Lf0Spec> {
        KiprecW::new(self, 12)
    }
    #[doc = "Bits 16:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn kp(&mut self) -> KpW<Lf1Lf0Spec> {
        KpW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lf1_lf0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lf1_lf0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Lf1Lf0Spec;
impl crate::RegisterSpec for Lf1Lf0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lf1_lf0::R`](R) reader structure"]
impl crate::Readable for Lf1Lf0Spec {}
#[doc = "`write(|w| ..)` method takes [`lf1_lf0::W`](W) writer structure"]
impl crate::Writable for Lf1Lf0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LF1_LF0 to value 0"]
impl crate::Resettable for Lf1Lf0Spec {
    const RESET_VALUE: u32 = 0;
}
