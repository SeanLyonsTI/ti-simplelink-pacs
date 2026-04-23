#[doc = "Register `MDMFWR` reader"]
pub type R = crate::R<MdmfwrSpec>;
#[doc = "Register `MDMFWR` writer"]
pub type W = crate::W<MdmfwrSpec>;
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
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn payloadin(&self) -> PayloadinR {
        PayloadinR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn payloadin(&mut self) -> PayloadinW<MdmfwrSpec> {
        PayloadinW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfwr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfwr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmfwrSpec;
impl crate::RegisterSpec for MdmfwrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmfwr::R`](R) reader structure"]
impl crate::Readable for MdmfwrSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmfwr::W`](W) writer structure"]
impl crate::Writable for MdmfwrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMFWR to value 0"]
impl crate::Resettable for MdmfwrSpec {
    const RESET_VALUE: u32 = 0;
}
