#[doc = "Register `DEMMAFC0_DEMFIFE1` reader"]
pub type R = crate::R<Demmafc0Demfife1Spec>;
#[doc = "Register `DEMMAFC0_DEMFIFE1` writer"]
pub type W = crate::W<Demmafc0Demfife1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Focfbregval {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Focfbregval> for u8 {
    #[inline(always)]
    fn from(variant: Focfbregval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Focfbregval {
    type Ux = u8;
}
impl crate::IsEnum for Focfbregval {}
#[doc = "Field `FOCFBREGVAL` reader - Internal. Only to be used through TI provided API."]
pub type FocfbregvalR = crate::FieldReader<Focfbregval>;
impl FocfbregvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Focfbregval> {
        match self.bits {
            255 => Some(Focfbregval::Allones),
            0 => Some(Focfbregval::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Focfbregval::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Focfbregval::Allzeros
    }
}
#[doc = "Field `FOCFBREGVAL` writer - Internal. Only to be used through TI provided API."]
pub type FocfbregvalW<'a, REG> = crate::FieldWriter<'a, REG, 8, Focfbregval>;
impl<'a, REG> FocfbregvalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Focfbregval::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Focfbregval::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Compval {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Compval> for u8 {
    #[inline(always)]
    fn from(variant: Compval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Compval {
    type Ux = u8;
}
impl crate::IsEnum for Compval {}
#[doc = "Field `COMPVAL` reader - Internal. Only to be used through TI provided API."]
pub type CompvalR = crate::FieldReader<Compval>;
impl CompvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Compval> {
        match self.bits {
            255 => Some(Compval::Allones),
            0 => Some(Compval::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Compval::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Compval::Allzeros
    }
}
#[doc = "Field `COMPVAL` writer - Internal. Only to be used through TI provided API."]
pub type CompvalW<'a, REG> = crate::FieldWriter<'a, REG, 8, Compval>;
impl<'a, REG> CompvalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Compval::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Compval::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn focfbregval(&self) -> FocfbregvalR {
        FocfbregvalR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn compval(&self) -> CompvalR {
        CompvalR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn focfbregval(&mut self) -> FocfbregvalW<Demmafc0Demfife1Spec> {
        FocfbregvalW::new(self, 0)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn compval(&mut self) -> CompvalW<Demmafc0Demfife1Spec> {
        CompvalW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmafc0_demfife1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmafc0_demfife1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demmafc0Demfife1Spec;
impl crate::RegisterSpec for Demmafc0Demfife1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demmafc0_demfife1::R`](R) reader structure"]
impl crate::Readable for Demmafc0Demfife1Spec {}
#[doc = "`write(|w| ..)` method takes [`demmafc0_demfife1::W`](W) writer structure"]
impl crate::Writable for Demmafc0Demfife1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMMAFC0_DEMFIFE1 to value 0"]
impl crate::Resettable for Demmafc0Demfife1Spec {
    const RESET_VALUE: u32 = 0;
}
