#[doc = "Register `MDMFRD_MDMFWR` reader"]
pub type R = crate::R<MdmfrdMdmfwrSpec>;
#[doc = "Register `MDMFRD_MDMFWR` writer"]
pub type W = crate::W<MdmfrdMdmfwrSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Payloadin {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Payloadin> for u16 {
    #[inline(always)]
    fn from(variant: Payloadin) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Payloadin {
    type Ux = u16;
}
impl crate::IsEnum for Payloadin {}
#[doc = "Field `PAYLOADIN` reader - Internal. Only to be used through TI provided API."]
pub type PayloadinR = crate::FieldReader<Payloadin>;
impl PayloadinR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Payloadin> {
        match self.bits {
            65535 => Some(Payloadin::Allones),
            0 => Some(Payloadin::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Payloadin::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Payloadin::Allzeros
    }
}
#[doc = "Field `PAYLOADIN` writer - Internal. Only to be used through TI provided API."]
pub type PayloadinW<'a, REG> = crate::FieldWriter<'a, REG, 16, Payloadin>;
impl<'a, REG> PayloadinW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Payloadin::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Payloadin::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Payloadout {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Payloadout> for u16 {
    #[inline(always)]
    fn from(variant: Payloadout) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Payloadout {
    type Ux = u16;
}
impl crate::IsEnum for Payloadout {}
#[doc = "Field `PAYLOADOUT` reader - Internal. Only to be used through TI provided API."]
pub type PayloadoutR = crate::FieldReader<Payloadout>;
impl PayloadoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Payloadout> {
        match self.bits {
            65535 => Some(Payloadout::Allones),
            0 => Some(Payloadout::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Payloadout::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Payloadout::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn payloadin(&self) -> PayloadinR {
        PayloadinR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn payloadout(&self) -> PayloadoutR {
        PayloadoutR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn payloadin(&mut self) -> PayloadinW<MdmfrdMdmfwrSpec> {
        PayloadinW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfrd_mdmfwr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfrd_mdmfwr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmfrdMdmfwrSpec;
impl crate::RegisterSpec for MdmfrdMdmfwrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmfrd_mdmfwr::R`](R) reader structure"]
impl crate::Readable for MdmfrdMdmfwrSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmfrd_mdmfwr::W`](W) writer structure"]
impl crate::Writable for MdmfrdMdmfwrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMFRD_MDMFWR to value 0"]
impl crate::Resettable for MdmfrdMdmfwrSpec {
    const RESET_VALUE: u32 = 0;
}
