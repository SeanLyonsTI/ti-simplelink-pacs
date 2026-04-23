#[doc = "Register `RFEAPI` reader"]
pub type R = crate::R<RfeapiSpec>;
#[doc = "Register `RFEAPI` writer"]
pub type W = crate::W<RfeapiSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Rfecmd {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Rfecmd> for u8 {
    #[inline(always)]
    fn from(variant: Rfecmd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rfecmd {
    type Ux = u8;
}
impl crate::IsEnum for Rfecmd {}
#[doc = "Field `RFECMD` reader - Internal. Only to be used through TI provided API."]
pub type RfecmdR = crate::FieldReader<Rfecmd>;
impl RfecmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rfecmd> {
        match self.bits {
            15 => Some(Rfecmd::Allones),
            0 => Some(Rfecmd::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Rfecmd::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Rfecmd::Allzeros
    }
}
#[doc = "Field `RFECMD` writer - Internal. Only to be used through TI provided API."]
pub type RfecmdW<'a, REG> = crate::FieldWriter<'a, REG, 4, Rfecmd>;
impl<'a, REG> RfecmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmd::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Rfecmd::Allzeros)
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
    pub fn rfecmd(&self) -> RfecmdR {
        RfecmdR::new((self.bits & 0x0f) as u8)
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
    pub fn rfecmd(&mut self) -> RfecmdW<RfeapiSpec> {
        RfecmdW::new(self, 0)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn protocolid(&mut self) -> ProtocolidW<RfeapiSpec> {
        ProtocolidW::new(self, 4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rfeapi::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rfeapi::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RfeapiSpec;
impl crate::RegisterSpec for RfeapiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfeapi::R`](R) reader structure"]
impl crate::Readable for RfeapiSpec {}
#[doc = "`write(|w| ..)` method takes [`rfeapi::W`](W) writer structure"]
impl crate::Writable for RfeapiSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RFEAPI to value 0"]
impl crate::Resettable for RfeapiSpec {
    const RESET_VALUE: u32 = 0;
}
