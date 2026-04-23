#[doc = "Register `DEMMISC0` reader"]
pub type R = crate::R<Demmisc0Spec>;
#[doc = "Register `DEMMISC0` writer"]
pub type W = crate::W<Demmisc0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Cmixn {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cmixn> for u16 {
    #[inline(always)]
    fn from(variant: Cmixn) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cmixn {
    type Ux = u16;
}
impl crate::IsEnum for Cmixn {}
#[doc = "Field `CMIXN` reader - Internal. Only to be used through TI provided API."]
pub type CmixnR = crate::FieldReader<Cmixn>;
impl CmixnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cmixn> {
        match self.bits {
            1023 => Some(Cmixn::Allones),
            0 => Some(Cmixn::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cmixn::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cmixn::Allzeros
    }
}
#[doc = "Field `CMIXN` writer - Internal. Only to be used through TI provided API."]
pub type CmixnW<'a, REG> = crate::FieldWriter<'a, REG, 10, Cmixn>;
impl<'a, REG> CmixnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cmixn::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cmixn::Allzeros)
    }
}
#[doc = "Field `CMIXNFINE` reader - Internal. Only to be used through TI provided API."]
pub type CmixnfineR = crate::FieldReader;
#[doc = "Field `CMIXNFINE` writer - Internal. Only to be used through TI provided API."]
pub type CmixnfineW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmixn(&self) -> CmixnR {
        CmixnR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmixnfine(&self) -> CmixnfineR {
        CmixnfineR::new(((self.bits >> 10) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cmixn(&mut self) -> CmixnW<Demmisc0Spec> {
        CmixnW::new(self, 0)
    }
    #[doc = "Bits 10:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cmixnfine(&mut self) -> CmixnfineW<Demmisc0Spec> {
        CmixnfineW::new(self, 10)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demmisc0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demmisc0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demmisc0Spec;
impl crate::RegisterSpec for Demmisc0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demmisc0::R`](R) reader structure"]
impl crate::Readable for Demmisc0Spec {}
#[doc = "`write(|w| ..)` method takes [`demmisc0::W`](W) writer structure"]
impl crate::Writable for Demmisc0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMMISC0 to value 0"]
impl crate::Resettable for Demmisc0Spec {
    const RESET_VALUE: u32 = 0;
}
