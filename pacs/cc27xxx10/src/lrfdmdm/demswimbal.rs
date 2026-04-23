#[doc = "Register `DEMSWIMBAL` reader"]
pub type R = crate::R<DemswimbalSpec>;
#[doc = "Register `DEMSWIMBAL` writer"]
pub type W = crate::W<DemswimbalSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Imbala {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Imbala> for u8 {
    #[inline(always)]
    fn from(variant: Imbala) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Imbala {
    type Ux = u8;
}
impl crate::IsEnum for Imbala {}
#[doc = "Field `IMBALA` reader - Internal. Only to be used through TI provided API."]
pub type ImbalaR = crate::FieldReader<Imbala>;
impl ImbalaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Imbala> {
        match self.bits {
            255 => Some(Imbala::Allones),
            0 => Some(Imbala::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Imbala::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Imbala::Allzeros
    }
}
#[doc = "Field `IMBALA` writer - Internal. Only to be used through TI provided API."]
pub type ImbalaW<'a, REG> = crate::FieldWriter<'a, REG, 8, Imbala>;
impl<'a, REG> ImbalaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Imbala::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Imbala::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Imbalb {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Imbalb> for u8 {
    #[inline(always)]
    fn from(variant: Imbalb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Imbalb {
    type Ux = u8;
}
impl crate::IsEnum for Imbalb {}
#[doc = "Field `IMBALB` reader - Internal. Only to be used through TI provided API."]
pub type ImbalbR = crate::FieldReader<Imbalb>;
impl ImbalbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Imbalb> {
        match self.bits {
            255 => Some(Imbalb::Allones),
            0 => Some(Imbalb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Imbalb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Imbalb::Allzeros
    }
}
#[doc = "Field `IMBALB` writer - Internal. Only to be used through TI provided API."]
pub type ImbalbW<'a, REG> = crate::FieldWriter<'a, REG, 8, Imbalb>;
impl<'a, REG> ImbalbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Imbalb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Imbalb::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn imbala(&self) -> ImbalaR {
        ImbalaR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn imbalb(&self) -> ImbalbR {
        ImbalbR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn imbala(&mut self) -> ImbalaW<DemswimbalSpec> {
        ImbalaW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn imbalb(&mut self) -> ImbalbW<DemswimbalSpec> {
        ImbalbW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demswimbal::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demswimbal::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DemswimbalSpec;
impl crate::RegisterSpec for DemswimbalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demswimbal::R`](R) reader structure"]
impl crate::Readable for DemswimbalSpec {}
#[doc = "`write(|w| ..)` method takes [`demswimbal::W`](W) writer structure"]
impl crate::Writable for DemswimbalSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMSWIMBAL to value 0"]
impl crate::Resettable for DemswimbalSpec {
    const RESET_VALUE: u32 = 0;
}
