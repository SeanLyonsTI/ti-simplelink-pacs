#[doc = "Register `PHINIT_PHEDISC` reader"]
pub type R = crate::R<PhinitPhediscSpec>;
#[doc = "Register `PHINIT_PHEDISC` writer"]
pub type W = crate::W<PhinitPhediscSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Thr {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Thr> for u16 {
    #[inline(always)]
    fn from(variant: Thr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Thr {
    type Ux = u16;
}
impl crate::IsEnum for Thr {}
#[doc = "Field `THR` reader - Internal. Only to be used through TI provided API."]
pub type ThrR = crate::FieldReader<Thr>;
impl ThrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Thr> {
        match self.bits {
            1023 => Some(Thr::Allones),
            0 => Some(Thr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Thr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Thr::Allzeros
    }
}
#[doc = "Field `THR` writer - Internal. Only to be used through TI provided API."]
pub type ThrW<'a, REG> = crate::FieldWriter<'a, REG, 10, Thr>;
impl<'a, REG> ThrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Thr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Thr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cnt {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cnt> for u8 {
    #[inline(always)]
    fn from(variant: Cnt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cnt {
    type Ux = u8;
}
impl crate::IsEnum for Cnt {}
#[doc = "Field `CNT` reader - Internal. Only to be used through TI provided API."]
pub type CntR = crate::FieldReader<Cnt>;
impl CntR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cnt> {
        match self.bits {
            15 => Some(Cnt::Allones),
            0 => Some(Cnt::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cnt::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cnt::Allzeros
    }
}
#[doc = "Field `CNT` writer - Internal. Only to be used through TI provided API."]
pub type CntW<'a, REG> = crate::FieldWriter<'a, REG, 4, Cnt>;
impl<'a, REG> CntW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cnt::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cnt::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Off {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Off> for u8 {
    #[inline(always)]
    fn from(variant: Off) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Off {
    type Ux = u8;
}
impl crate::IsEnum for Off {}
#[doc = "Field `OFF` reader - Internal. Only to be used through TI provided API."]
pub type OffR = crate::FieldReader<Off>;
impl OffR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Off> {
        match self.bits {
            255 => Some(Off::Allones),
            0 => Some(Off::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Off::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Off::Allzeros
    }
}
#[doc = "Field `OFF` writer - Internal. Only to be used through TI provided API."]
pub type OffW<'a, REG> = crate::FieldWriter<'a, REG, 8, Off>;
impl<'a, REG> OffW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Off::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Off::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thr(&self) -> ThrR {
        ThrR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cnt(&self) -> CntR {
        CntR::new(((self.bits >> 10) & 0x0f) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(&self) -> OffR {
        OffR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn thr(&mut self) -> ThrW<PhinitPhediscSpec> {
        ThrW::new(self, 0)
    }
    #[doc = "Bits 10:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cnt(&mut self) -> CntW<PhinitPhediscSpec> {
        CntW::new(self, 10)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn off(&mut self) -> OffW<PhinitPhediscSpec> {
        OffW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`phinit_phedisc::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`phinit_phedisc::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PhinitPhediscSpec;
impl crate::RegisterSpec for PhinitPhediscSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`phinit_phedisc::R`](R) reader structure"]
impl crate::Readable for PhinitPhediscSpec {}
#[doc = "`write(|w| ..)` method takes [`phinit_phedisc::W`](W) writer structure"]
impl crate::Writable for PhinitPhediscSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PHINIT_PHEDISC to value 0"]
impl crate::Resettable for PhinitPhediscSpec {
    const RESET_VALUE: u32 = 0;
}
