#[doc = "Register `DEMDSBU` reader"]
pub type R = crate::R<DemdsbuSpec>;
#[doc = "Register `DEMDSBU` writer"]
pub type W = crate::W<DemdsbuSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dsbudelay {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Dsbudelay> for u8 {
    #[inline(always)]
    fn from(variant: Dsbudelay) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dsbudelay {
    type Ux = u8;
}
impl crate::IsEnum for Dsbudelay {}
#[doc = "Field `DSBUDELAY` reader - Internal. Only to be used through TI provided API."]
pub type DsbudelayR = crate::FieldReader<Dsbudelay>;
impl DsbudelayR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dsbudelay> {
        match self.bits {
            255 => Some(Dsbudelay::Allones),
            0 => Some(Dsbudelay::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Dsbudelay::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Dsbudelay::Allzeros
    }
}
#[doc = "Field `DSBUDELAY` writer - Internal. Only to be used through TI provided API."]
pub type DsbudelayW<'a, REG> = crate::FieldWriter<'a, REG, 8, Dsbudelay>;
impl<'a, REG> DsbudelayW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbudelay::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbudelay::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dsbuavglength {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Dsbuavglength> for u8 {
    #[inline(always)]
    fn from(variant: Dsbuavglength) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dsbuavglength {
    type Ux = u8;
}
impl crate::IsEnum for Dsbuavglength {}
#[doc = "Field `DSBUAVGLENGTH` reader - Internal. Only to be used through TI provided API."]
pub type DsbuavglengthR = crate::FieldReader<Dsbuavglength>;
impl DsbuavglengthR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dsbuavglength> {
        match self.bits {
            255 => Some(Dsbuavglength::Allones),
            0 => Some(Dsbuavglength::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Dsbuavglength::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Dsbuavglength::Allzeros
    }
}
#[doc = "Field `DSBUAVGLENGTH` writer - Internal. Only to be used through TI provided API."]
pub type DsbuavglengthW<'a, REG> = crate::FieldWriter<'a, REG, 8, Dsbuavglength>;
impl<'a, REG> DsbuavglengthW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbuavglength::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Dsbuavglength::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dsbudelay(&self) -> DsbudelayR {
        DsbudelayR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dsbuavglength(&self) -> DsbuavglengthR {
        DsbuavglengthR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsbudelay(&mut self) -> DsbudelayW<DemdsbuSpec> {
        DsbudelayW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsbuavglength(&mut self) -> DsbuavglengthW<DemdsbuSpec> {
        DsbuavglengthW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsbu::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsbu::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DemdsbuSpec;
impl crate::RegisterSpec for DemdsbuSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demdsbu::R`](R) reader structure"]
impl crate::Readable for DemdsbuSpec {}
#[doc = "`write(|w| ..)` method takes [`demdsbu::W`](W) writer structure"]
impl crate::Writable for DemdsbuSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMDSBU to value 0"]
impl crate::Resettable for DemdsbuSpec {
    const RESET_VALUE: u32 = 0;
}
