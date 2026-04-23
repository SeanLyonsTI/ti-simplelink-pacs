#[doc = "Register `MDMSYNCA` reader"]
pub type R = crate::R<MdmsyncaSpec>;
#[doc = "Register `MDMSYNCA` writer"]
pub type W = crate::W<MdmsyncaSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Swa {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Swa> for u32 {
    #[inline(always)]
    fn from(variant: Swa) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Swa {
    type Ux = u32;
}
impl crate::IsEnum for Swa {}
#[doc = "Field `SWA` reader - Internal. Only to be used through TI provided API."]
pub type SwaR = crate::FieldReader<Swa>;
impl SwaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Swa> {
        match self.bits {
            65535 => Some(Swa::Allones),
            0 => Some(Swa::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Swa::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Swa::Allzeros
    }
}
#[doc = "Field `SWA` writer - Internal. Only to be used through TI provided API."]
pub type SwaW<'a, REG> = crate::FieldWriter<'a, REG, 32, Swa>;
impl<'a, REG> SwaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u32>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Swa::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Swa::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swa(&self) -> SwaR {
        SwaR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn swa(&mut self) -> SwaW<MdmsyncaSpec> {
        SwaW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmsynca::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmsynca::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmsyncaSpec;
impl crate::RegisterSpec for MdmsyncaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmsynca::R`](R) reader structure"]
impl crate::Readable for MdmsyncaSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmsynca::W`](W) writer structure"]
impl crate::Writable for MdmsyncaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMSYNCA to value 0"]
impl crate::Resettable for MdmsyncaSpec {
    const RESET_VALUE: u32 = 0;
}
