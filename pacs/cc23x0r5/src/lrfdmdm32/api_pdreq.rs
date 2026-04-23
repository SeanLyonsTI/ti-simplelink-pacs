#[doc = "Register `API_PDREQ` reader"]
pub type R = crate::R<ApiPdreqSpec>;
#[doc = "Register `API_PDREQ` writer"]
pub type W = crate::W<ApiPdreqSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topsmpdreq {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Topsmpdreq> for bool {
    #[inline(always)]
    fn from(variant: Topsmpdreq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOPSMPDREQ` reader - Internal. Only to be used through TI provided API."]
pub type TopsmpdreqR = crate::BitReader<Topsmpdreq>;
impl TopsmpdreqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Topsmpdreq {
        match self.bits {
            true => Topsmpdreq::On,
            false => Topsmpdreq::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Topsmpdreq::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Topsmpdreq::Off
    }
}
#[doc = "Field `TOPSMPDREQ` writer - Internal. Only to be used through TI provided API."]
pub type TopsmpdreqW<'a, REG> = crate::BitWriter<'a, REG, Topsmpdreq>;
impl<'a, REG> TopsmpdreqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Topsmpdreq::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Topsmpdreq::Off)
    }
}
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
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn topsmpdreq(&self) -> TopsmpdreqR {
        TopsmpdreqR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmcmd(&self) -> MdmcmdR {
        MdmcmdR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn protocolid(&self) -> ProtocolidR {
        ProtocolidR::new(((self.bits >> 20) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn topsmpdreq(&mut self) -> TopsmpdreqW<ApiPdreqSpec> {
        TopsmpdreqW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`api_pdreq::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`api_pdreq::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ApiPdreqSpec;
impl crate::RegisterSpec for ApiPdreqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`api_pdreq::R`](R) reader structure"]
impl crate::Readable for ApiPdreqSpec {}
#[doc = "`write(|w| ..)` method takes [`api_pdreq::W`](W) writer structure"]
impl crate::Writable for ApiPdreqSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets API_PDREQ to value 0"]
impl crate::Resettable for ApiPdreqSpec {
    const RESET_VALUE: u32 = 0;
}
