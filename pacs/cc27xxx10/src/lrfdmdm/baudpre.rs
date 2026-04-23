#[doc = "Register `BAUDPRE` reader"]
pub type R = crate::R<BaudpreSpec>;
#[doc = "Register `BAUDPRE` writer"]
pub type W = crate::W<BaudpreSpec>;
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
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn prescaler(&mut self) -> PrescalerW<BaudpreSpec> {
        PrescalerW::new(self, 0)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn extrateword(&mut self) -> ExtratewordW<BaudpreSpec> {
        ExtratewordW::new(self, 8)
    }
    #[doc = "Bits 13:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn alignvalue(&mut self) -> AlignvalueW<BaudpreSpec> {
        AlignvalueW::new(self, 13)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`baudpre::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`baudpre::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BaudpreSpec;
impl crate::RegisterSpec for BaudpreSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`baudpre::R`](R) reader structure"]
impl crate::Readable for BaudpreSpec {}
#[doc = "`write(|w| ..)` method takes [`baudpre::W`](W) writer structure"]
impl crate::Writable for BaudpreSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets BAUDPRE to value 0"]
impl crate::Resettable for BaudpreSpec {
    const RESET_VALUE: u32 = 0;
}
