#[doc = "Register `DEMFIDC2_DEMFIDC1` reader"]
pub type R = crate::R<Demfidc2Demfidc1Spec>;
#[doc = "Register `DEMFIDC2_DEMFIDC1` writer"]
pub type W = crate::W<Demfidc2Demfidc1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Compival {
    #[doc = "8191: Internal. Only to be used through TI provided API."]
    Allones = 8191,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Compival> for u16 {
    #[inline(always)]
    fn from(variant: Compival) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Compival {
    type Ux = u16;
}
impl crate::IsEnum for Compival {}
#[doc = "Field `COMPIVAL` reader - Internal. Only to be used through TI provided API."]
pub type CompivalR = crate::FieldReader<Compival>;
impl CompivalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Compival> {
        match self.bits {
            8191 => Some(Compival::Allones),
            0 => Some(Compival::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Compival::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Compival::Allzeros
    }
}
#[doc = "Field `COMPIVAL` writer - Internal. Only to be used through TI provided API."]
pub type CompivalW<'a, REG> = crate::FieldWriter<'a, REG, 13, Compival>;
impl<'a, REG> CompivalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Compival::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Compival::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Compqval {
    #[doc = "8191: Internal. Only to be used through TI provided API."]
    Allones = 8191,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Compqval> for u16 {
    #[inline(always)]
    fn from(variant: Compqval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Compqval {
    type Ux = u16;
}
impl crate::IsEnum for Compqval {}
#[doc = "Field `COMPQVAL` reader - Internal. Only to be used through TI provided API."]
pub type CompqvalR = crate::FieldReader<Compqval>;
impl CompqvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Compqval> {
        match self.bits {
            8191 => Some(Compqval::Allones),
            0 => Some(Compqval::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Compqval::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Compqval::Allzeros
    }
}
#[doc = "Field `COMPQVAL` writer - Internal. Only to be used through TI provided API."]
pub type CompqvalW<'a, REG> = crate::FieldWriter<'a, REG, 13, Compqval>;
impl<'a, REG> CompqvalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Compqval::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Compqval::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn compival(&self) -> CompivalR {
        CompivalR::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bits 16:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn compqval(&self) -> CompqvalR {
        CompqvalR::new(((self.bits >> 16) & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn compival(&mut self) -> CompivalW<Demfidc2Demfidc1Spec> {
        CompivalW::new(self, 0)
    }
    #[doc = "Bits 16:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn compqval(&mut self) -> CompqvalW<Demfidc2Demfidc1Spec> {
        CompqvalW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfidc2_demfidc1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfidc2_demfidc1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfidc2Demfidc1Spec;
impl crate::RegisterSpec for Demfidc2Demfidc1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfidc2_demfidc1::R`](R) reader structure"]
impl crate::Readable for Demfidc2Demfidc1Spec {}
#[doc = "`write(|w| ..)` method takes [`demfidc2_demfidc1::W`](W) writer structure"]
impl crate::Writable for Demfidc2Demfidc1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMFIDC2_DEMFIDC1 to value 0"]
impl crate::Resettable for Demfidc2Demfidc1Spec {
    const RESET_VALUE: u32 = 0;
}
