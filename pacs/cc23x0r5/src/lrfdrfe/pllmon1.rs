#[doc = "Register `PLLMON1` reader"]
pub type R = crate::R<Pllmon1Spec>;
#[doc = "Register `PLLMON1` writer"]
pub type W = crate::W<Pllmon1Spec>;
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
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phelockthr(&self) -> PhelockthrR {
        PhelockthrR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phelockcnt(&self) -> PhelockcntR {
        PhelockcntR::new(((self.bits >> 8) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phelockthr(&mut self) -> PhelockthrW<Pllmon1Spec> {
        PhelockthrW::new(self, 0)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phelockcnt(&mut self) -> PhelockcntW<Pllmon1Spec> {
        PhelockcntW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllmon1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllmon1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pllmon1Spec;
impl crate::RegisterSpec for Pllmon1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pllmon1::R`](R) reader structure"]
impl crate::Readable for Pllmon1Spec {}
#[doc = "`write(|w| ..)` method takes [`pllmon1::W`](W) writer structure"]
impl crate::Writable for Pllmon1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PLLMON1 to value 0"]
impl crate::Resettable for Pllmon1Spec {
    const RESET_VALUE: u32 = 0;
}
