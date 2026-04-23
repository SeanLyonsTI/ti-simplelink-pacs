#[doc = "Register `PBECMDIN_PBECMDOUT` reader"]
pub type R = crate::R<PbecmdinPbecmdoutSpec>;
#[doc = "Register `PBECMDIN_PBECMDOUT` writer"]
pub type W = crate::W<PbecmdinPbecmdoutSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PbecmdoutVal {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<PbecmdoutVal> for u8 {
    #[inline(always)]
    fn from(variant: PbecmdoutVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PbecmdoutVal {
    type Ux = u8;
}
impl crate::IsEnum for PbecmdoutVal {}
#[doc = "Field `PBECMDOUT_VAL` reader - Internal. Only to be used through TI provided API."]
pub type PbecmdoutValR = crate::FieldReader<PbecmdoutVal>;
impl PbecmdoutValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PbecmdoutVal> {
        match self.bits {
            15 => Some(PbecmdoutVal::Allones),
            0 => Some(PbecmdoutVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == PbecmdoutVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == PbecmdoutVal::Allzeros
    }
}
#[doc = "Field `PBECMDOUT_VAL` writer - Internal. Only to be used through TI provided API."]
pub type PbecmdoutValW<'a, REG> = crate::FieldWriter<'a, REG, 4, PbecmdoutVal>;
impl<'a, REG> PbecmdoutValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(PbecmdoutVal::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(PbecmdoutVal::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PbecmdinVal {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<PbecmdinVal> for u8 {
    #[inline(always)]
    fn from(variant: PbecmdinVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PbecmdinVal {
    type Ux = u8;
}
impl crate::IsEnum for PbecmdinVal {}
#[doc = "Field `PBECMDIN_VAL` reader - Internal. Only to be used through TI provided API."]
pub type PbecmdinValR = crate::FieldReader<PbecmdinVal>;
impl PbecmdinValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PbecmdinVal> {
        match self.bits {
            15 => Some(PbecmdinVal::Allones),
            0 => Some(PbecmdinVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == PbecmdinVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == PbecmdinVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbecmdout_val(&self) -> PbecmdoutValR {
        PbecmdoutValR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbecmdin_val(&self) -> PbecmdinValR {
        PbecmdinValR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pbecmdout_val(&mut self) -> PbecmdoutValW<PbecmdinPbecmdoutSpec> {
        PbecmdoutValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pbecmdin_pbecmdout::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pbecmdin_pbecmdout::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PbecmdinPbecmdoutSpec;
impl crate::RegisterSpec for PbecmdinPbecmdoutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pbecmdin_pbecmdout::R`](R) reader structure"]
impl crate::Readable for PbecmdinPbecmdoutSpec {}
#[doc = "`write(|w| ..)` method takes [`pbecmdin_pbecmdout::W`](W) writer structure"]
impl crate::Writable for PbecmdinPbecmdoutSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PBECMDIN_PBECMDOUT to value 0"]
impl crate::Resettable for PbecmdinPbecmdoutSpec {
    const RESET_VALUE: u32 = 0;
}
