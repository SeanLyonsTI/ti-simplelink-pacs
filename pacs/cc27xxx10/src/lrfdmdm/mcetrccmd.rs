#[doc = "Register `MCETRCCMD` reader"]
pub type R = crate::R<McetrccmdSpec>;
#[doc = "Register `MCETRCCMD` writer"]
pub type W = crate::W<McetrccmdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pkthdr {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Pkthdr> for u8 {
    #[inline(always)]
    fn from(variant: Pkthdr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pkthdr {
    type Ux = u8;
}
impl crate::IsEnum for Pkthdr {}
#[doc = "Field `PKTHDR` reader - Internal. Only to be used through TI provided API."]
pub type PkthdrR = crate::FieldReader<Pkthdr>;
impl PkthdrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pkthdr> {
        match self.bits {
            255 => Some(Pkthdr::Allones),
            0 => Some(Pkthdr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Pkthdr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Pkthdr::Allzeros
    }
}
#[doc = "Field `PKTHDR` writer - Internal. Only to be used through TI provided API."]
pub type PkthdrW<'a, REG> = crate::FieldWriter<'a, REG, 8, Pkthdr>;
impl<'a, REG> PkthdrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Pkthdr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Pkthdr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Parcnt {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Allones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Parcnt> for u8 {
    #[inline(always)]
    fn from(variant: Parcnt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Parcnt {
    type Ux = u8;
}
impl crate::IsEnum for Parcnt {}
#[doc = "Field `PARCNT` reader - Internal. Only to be used through TI provided API."]
pub type ParcntR = crate::FieldReader<Parcnt>;
impl ParcntR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Parcnt> {
        match self.bits {
            3 => Some(Parcnt::Allones),
            0 => Some(Parcnt::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Parcnt::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Parcnt::Allzeros
    }
}
#[doc = "Field `PARCNT` writer - Internal. Only to be used through TI provided API."]
pub type ParcntW<'a, REG> = crate::FieldWriter<'a, REG, 2, Parcnt>;
impl<'a, REG> ParcntW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Parcnt::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Parcnt::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pkthdr(&self) -> PkthdrR {
        PkthdrR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn parcnt(&self) -> ParcntR {
        ParcntR::new(((self.bits >> 8) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pkthdr(&mut self) -> PkthdrW<McetrccmdSpec> {
        PkthdrW::new(self, 0)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn parcnt(&mut self) -> ParcntW<McetrccmdSpec> {
        ParcntW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcetrccmd::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcetrccmd::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McetrccmdSpec;
impl crate::RegisterSpec for McetrccmdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcetrccmd::R`](R) reader structure"]
impl crate::Readable for McetrccmdSpec {}
#[doc = "`write(|w| ..)` method takes [`mcetrccmd::W`](W) writer structure"]
impl crate::Writable for McetrccmdSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCETRCCMD to value 0"]
impl crate::Resettable for McetrccmdSpec {
    const RESET_VALUE: u32 = 0;
}
