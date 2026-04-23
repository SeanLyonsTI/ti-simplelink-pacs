#[doc = "Register `MODMAIN` reader"]
pub type R = crate::R<ModmainSpec>;
#[doc = "Register `MODMAIN` writer"]
pub type W = crate::W<ModmainSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Modlevels {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Lvl8 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Lvl4 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Lvl2 = 0,
}
impl From<Modlevels> for u8 {
    #[inline(always)]
    fn from(variant: Modlevels) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Modlevels {
    type Ux = u8;
}
impl crate::IsEnum for Modlevels {}
#[doc = "Field `MODLEVELS` reader - Internal. Only to be used through TI provided API."]
pub type ModlevelsR = crate::FieldReader<Modlevels>;
impl ModlevelsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Modlevels> {
        match self.bits {
            2 => Some(Modlevels::Lvl8),
            1 => Some(Modlevels::Lvl4),
            0 => Some(Modlevels::Lvl2),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lvl8(&self) -> bool {
        *self == Modlevels::Lvl8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lvl4(&self) -> bool {
        *self == Modlevels::Lvl4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lvl2(&self) -> bool {
        *self == Modlevels::Lvl2
    }
}
#[doc = "Field `MODLEVELS` writer - Internal. Only to be used through TI provided API."]
pub type ModlevelsW<'a, REG> = crate::FieldWriter<'a, REG, 2, Modlevels>;
impl<'a, REG> ModlevelsW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lvl8(self) -> &'a mut crate::W<REG> {
        self.variant(Modlevels::Lvl8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lvl4(self) -> &'a mut crate::W<REG> {
        self.variant(Modlevels::Lvl4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lvl2(self) -> &'a mut crate::W<REG> {
        self.variant(Modlevels::Lvl2)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fecselect {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Blr = 3,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ieee15_4 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Nosel = 0,
}
impl From<Fecselect> for u8 {
    #[inline(always)]
    fn from(variant: Fecselect) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Fecselect {
    type Ux = u8;
}
impl crate::IsEnum for Fecselect {}
#[doc = "Field `FECSELECT` reader - Internal. Only to be used through TI provided API."]
pub type FecselectR = crate::FieldReader<Fecselect>;
impl FecselectR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Fecselect> {
        match self.bits {
            3 => Some(Fecselect::Blr),
            1 => Some(Fecselect::Ieee15_4),
            0 => Some(Fecselect::Nosel),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_blr(&self) -> bool {
        *self == Fecselect::Blr
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ieee15_4(&self) -> bool {
        *self == Fecselect::Ieee15_4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nosel(&self) -> bool {
        *self == Fecselect::Nosel
    }
}
#[doc = "Field `FECSELECT` writer - Internal. Only to be used through TI provided API."]
pub type FecselectW<'a, REG> = crate::FieldWriter<'a, REG, 2, Fecselect>;
impl<'a, REG> FecselectW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn blr(self) -> &'a mut crate::W<REG> {
        self.variant(Fecselect::Blr)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ieee15_4(self) -> &'a mut crate::W<REG> {
        self.variant(Fecselect::Ieee15_4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nosel(self) -> &'a mut crate::W<REG> {
        self.variant(Fecselect::Nosel)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn modlevels(&self) -> ModlevelsR {
        ModlevelsR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fecselect(&self) -> FecselectR {
        FecselectR::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn modlevels(&mut self) -> ModlevelsW<ModmainSpec> {
        ModlevelsW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fecselect(&mut self) -> FecselectW<ModmainSpec> {
        FecselectW::new(self, 2)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modmain::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modmain::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ModmainSpec;
impl crate::RegisterSpec for ModmainSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`modmain::R`](R) reader structure"]
impl crate::Readable for ModmainSpec {}
#[doc = "`write(|w| ..)` method takes [`modmain::W`](W) writer structure"]
impl crate::Writable for ModmainSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MODMAIN to value 0"]
impl crate::Resettable for ModmainSpec {
    const RESET_VALUE: u32 = 0;
}
