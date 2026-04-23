#[doc = "Register `MODMAIN_BAUDPRE` reader"]
pub type R = crate::R<ModmainBaudpreSpec>;
#[doc = "Register `MODMAIN_BAUDPRE` writer"]
pub type W = crate::W<ModmainBaudpreSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Prescaler {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Prescaler> for u8 {
    #[inline(always)]
    fn from(variant: Prescaler) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Prescaler {
    type Ux = u8;
}
impl crate::IsEnum for Prescaler {}
#[doc = "Field `PRESCALER` reader - Internal. Only to be used through TI provided API."]
pub type PrescalerR = crate::FieldReader<Prescaler>;
impl PrescalerR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Prescaler> {
        match self.bits {
            255 => Some(Prescaler::Allones),
            0 => Some(Prescaler::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Prescaler::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Prescaler::Allzeros
    }
}
#[doc = "Field `PRESCALER` writer - Internal. Only to be used through TI provided API."]
pub type PrescalerW<'a, REG> = crate::FieldWriter<'a, REG, 8, Prescaler>;
impl<'a, REG> PrescalerW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Prescaler::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Prescaler::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Extrateword {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Extrateword> for u8 {
    #[inline(always)]
    fn from(variant: Extrateword) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Extrateword {
    type Ux = u8;
}
impl crate::IsEnum for Extrateword {}
#[doc = "Field `EXTRATEWORD` reader - Internal. Only to be used through TI provided API."]
pub type ExtratewordR = crate::FieldReader<Extrateword>;
impl ExtratewordR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Extrateword> {
        match self.bits {
            31 => Some(Extrateword::Allones),
            0 => Some(Extrateword::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Extrateword::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Extrateword::Allzeros
    }
}
#[doc = "Field `EXTRATEWORD` writer - Internal. Only to be used through TI provided API."]
pub type ExtratewordW<'a, REG> = crate::FieldWriter<'a, REG, 5, Extrateword>;
impl<'a, REG> ExtratewordW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Extrateword::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Extrateword::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Alignvalue {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Allones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Alignvalue> for u8 {
    #[inline(always)]
    fn from(variant: Alignvalue) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Alignvalue {
    type Ux = u8;
}
impl crate::IsEnum for Alignvalue {}
#[doc = "Field `ALIGNVALUE` reader - Internal. Only to be used through TI provided API."]
pub type AlignvalueR = crate::FieldReader<Alignvalue>;
impl AlignvalueR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Alignvalue> {
        match self.bits {
            7 => Some(Alignvalue::Allones),
            0 => Some(Alignvalue::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Alignvalue::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Alignvalue::Allzeros
    }
}
#[doc = "Field `ALIGNVALUE` writer - Internal. Only to be used through TI provided API."]
pub type AlignvalueW<'a, REG> = crate::FieldWriter<'a, REG, 3, Alignvalue>;
impl<'a, REG> AlignvalueW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Alignvalue::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Alignvalue::Allzeros)
    }
}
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
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn prescaler(&self) -> PrescalerR {
        PrescalerR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn extrateword(&self) -> ExtratewordR {
        ExtratewordR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 13:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alignvalue(&self) -> AlignvalueR {
        AlignvalueR::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn modlevels(&self) -> ModlevelsR {
        ModlevelsR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fecselect(&self) -> FecselectR {
        FecselectR::new(((self.bits >> 18) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn prescaler(&mut self) -> PrescalerW<ModmainBaudpreSpec> {
        PrescalerW::new(self, 0)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn extrateword(&mut self) -> ExtratewordW<ModmainBaudpreSpec> {
        ExtratewordW::new(self, 8)
    }
    #[doc = "Bits 13:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn alignvalue(&mut self) -> AlignvalueW<ModmainBaudpreSpec> {
        AlignvalueW::new(self, 13)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn modlevels(&mut self) -> ModlevelsW<ModmainBaudpreSpec> {
        ModlevelsW::new(self, 16)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fecselect(&mut self) -> FecselectW<ModmainBaudpreSpec> {
        FecselectW::new(self, 18)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modmain_baudpre::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modmain_baudpre::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ModmainBaudpreSpec;
impl crate::RegisterSpec for ModmainBaudpreSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`modmain_baudpre::R`](R) reader structure"]
impl crate::Readable for ModmainBaudpreSpec {}
#[doc = "`write(|w| ..)` method takes [`modmain_baudpre::W`](W) writer structure"]
impl crate::Writable for ModmainBaudpreSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MODMAIN_BAUDPRE to value 0"]
impl crate::Resettable for ModmainBaudpreSpec {
    const RESET_VALUE: u32 = 0;
}
