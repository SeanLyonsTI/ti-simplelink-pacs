#[doc = "Register `PA2` reader"]
pub type R = crate::R<Pa2Spec>;
#[doc = "Register `PA2` writer"]
pub type W = crate::W<Pa2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trim {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Max = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Trim> for u8 {
    #[inline(always)]
    fn from(variant: Trim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trim {
    type Ux = u8;
}
impl crate::IsEnum for Trim {}
#[doc = "Field `TRIM` reader - Internal. Only to be used through TI provided API."]
pub type TrimR = crate::FieldReader<Trim>;
impl TrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trim> {
        match self.bits {
            31 => Some(Trim::Max),
            0 => Some(Trim::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Trim::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Trim::Min
    }
}
#[doc = "Field `TRIM` writer - Internal. Only to be used through TI provided API."]
pub type TrimW<'a, REG> = crate::FieldWriter<'a, REG, 5, Trim>;
impl<'a, REG> TrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Trim::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Trim::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Spare5 {
    #[doc = "2047: Internal. Only to be used through TI provided API."]
    Max = 2047,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Spare5> for u16 {
    #[inline(always)]
    fn from(variant: Spare5) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare5 {
    type Ux = u16;
}
impl crate::IsEnum for Spare5 {}
#[doc = "Field `SPARE5` reader - Internal. Only to be used through TI provided API."]
pub type Spare5R = crate::FieldReader<Spare5>;
impl Spare5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare5> {
        match self.bits {
            2047 => Some(Spare5::Max),
            0 => Some(Spare5::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Spare5::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Spare5::Min
    }
}
#[doc = "Field `SPARE5` writer - Internal. Only to be used through TI provided API."]
pub type Spare5W<'a, REG> = crate::FieldWriter<'a, REG, 11, Spare5>;
impl<'a, REG> Spare5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Spare5::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Spare5::Min)
    }
}
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trim(&self) -> TrimR {
        TrimR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare5(&self) -> Spare5R {
        Spare5R::new(((self.bits >> 5) & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trim(&mut self) -> TrimW<Pa2Spec> {
        TrimW::new(self, 0)
    }
    #[doc = "Bits 5:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare5(&mut self) -> Spare5W<Pa2Spec> {
        Spare5W::new(self, 5)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pa2Spec;
impl crate::RegisterSpec for Pa2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pa2::R`](R) reader structure"]
impl crate::Readable for Pa2Spec {}
#[doc = "`write(|w| ..)` method takes [`pa2::W`](W) writer structure"]
impl crate::Writable for Pa2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PA2 to value 0"]
impl crate::Resettable for Pa2Spec {
    const RESET_VALUE: u32 = 0;
}
