#[doc = "Register `MDMFCFG` reader"]
pub type R = crate::R<MdmfcfgSpec>;
#[doc = "Register `MDMFCFG` writer"]
pub type W = crate::W<MdmfcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Aemptythr {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Aemptythr> for u8 {
    #[inline(always)]
    fn from(variant: Aemptythr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Aemptythr {
    type Ux = u8;
}
impl crate::IsEnum for Aemptythr {}
#[doc = "Field `AEMPTYTHR` reader - Internal. Only to be used through TI provided API."]
pub type AemptythrR = crate::FieldReader<Aemptythr>;
impl AemptythrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Aemptythr> {
        match self.bits {
            255 => Some(Aemptythr::Allones),
            0 => Some(Aemptythr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Aemptythr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Aemptythr::Allzeros
    }
}
#[doc = "Field `AEMPTYTHR` writer - Internal. Only to be used through TI provided API."]
pub type AemptythrW<'a, REG> = crate::FieldWriter<'a, REG, 8, Aemptythr>;
impl<'a, REG> AemptythrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Aemptythr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Aemptythr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Afullthr {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Afullthr> for u8 {
    #[inline(always)]
    fn from(variant: Afullthr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Afullthr {
    type Ux = u8;
}
impl crate::IsEnum for Afullthr {}
#[doc = "Field `AFULLTHR` reader - Internal. Only to be used through TI provided API."]
pub type AfullthrR = crate::FieldReader<Afullthr>;
impl AfullthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Afullthr> {
        match self.bits {
            255 => Some(Afullthr::Allones),
            0 => Some(Afullthr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Afullthr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Afullthr::Allzeros
    }
}
#[doc = "Field `AFULLTHR` writer - Internal. Only to be used through TI provided API."]
pub type AfullthrW<'a, REG> = crate::FieldWriter<'a, REG, 8, Afullthr>;
impl<'a, REG> AfullthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Afullthr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Afullthr::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn aemptythr(&self) -> AemptythrR {
        AemptythrR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn afullthr(&self) -> AfullthrR {
        AfullthrR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn aemptythr(&mut self) -> AemptythrW<MdmfcfgSpec> {
        AemptythrW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn afullthr(&mut self) -> AfullthrW<MdmfcfgSpec> {
        AfullthrW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmfcfgSpec;
impl crate::RegisterSpec for MdmfcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmfcfg::R`](R) reader structure"]
impl crate::Readable for MdmfcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmfcfg::W`](W) writer structure"]
impl crate::Writable for MdmfcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMFCFG to value 0"]
impl crate::Resettable for MdmfcfgSpec {
    const RESET_VALUE: u32 = 0;
}
