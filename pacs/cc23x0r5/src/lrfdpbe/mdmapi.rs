#[doc = "Register `MDMAPI` reader"]
pub type R = crate::R<MdmapiSpec>;
#[doc = "Register `MDMAPI` writer"]
pub type W = crate::W<MdmapiSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mdmcmd {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Mdmcmd> for u8 {
    #[inline(always)]
    fn from(variant: Mdmcmd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mdmcmd {
    type Ux = u8;
}
impl crate::IsEnum for Mdmcmd {}
#[doc = "Field `MDMCMD` reader - Internal. Only to be used through TI provided API."]
pub type MdmcmdR = crate::FieldReader<Mdmcmd>;
impl MdmcmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mdmcmd> {
        match self.bits {
            15 => Some(Mdmcmd::Allones),
            0 => Some(Mdmcmd::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Mdmcmd::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Mdmcmd::Allzeros
    }
}
#[doc = "Field `MDMCMD` writer - Internal. Only to be used through TI provided API."]
pub type MdmcmdW<'a, REG> = crate::FieldWriter<'a, REG, 4, Mdmcmd>;
impl<'a, REG> MdmcmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmd::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmcmd::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Protocolid {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Protocolid> for u8 {
    #[inline(always)]
    fn from(variant: Protocolid) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Protocolid {
    type Ux = u8;
}
impl crate::IsEnum for Protocolid {}
#[doc = "Field `PROTOCOLID` reader - Internal. Only to be used through TI provided API."]
pub type ProtocolidR = crate::FieldReader<Protocolid>;
impl ProtocolidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Protocolid> {
        match self.bits {
            15 => Some(Protocolid::Allones),
            0 => Some(Protocolid::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Protocolid::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Protocolid::Allzeros
    }
}
#[doc = "Field `PROTOCOLID` writer - Internal. Only to be used through TI provided API."]
pub type ProtocolidW<'a, REG> = crate::FieldWriter<'a, REG, 4, Protocolid>;
impl<'a, REG> ProtocolidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Protocolid::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Protocolid::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmcmd(&self) -> MdmcmdR {
        MdmcmdR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn protocolid(&self) -> ProtocolidR {
        ProtocolidR::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmcmd(&mut self) -> MdmcmdW<MdmapiSpec> {
        MdmcmdW::new(self, 0)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn protocolid(&mut self) -> ProtocolidW<MdmapiSpec> {
        ProtocolidW::new(self, 4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmapi::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmapi::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmapiSpec;
impl crate::RegisterSpec for MdmapiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmapi::R`](R) reader structure"]
impl crate::Readable for MdmapiSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmapi::W`](W) writer structure"]
impl crate::Writable for MdmapiSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMAPI to value 0"]
impl crate::Resettable for MdmapiSpec {
    const RESET_VALUE: u32 = 0;
}
