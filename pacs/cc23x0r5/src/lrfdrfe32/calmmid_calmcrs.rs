#[doc = "Register `CALMMID_CALMCRS` reader"]
pub type R = crate::R<CalmmidCalmcrsSpec>;
#[doc = "Register `CALMMID_CALMCRS` writer"]
pub type W = crate::W<CalmmidCalmcrsSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum CalmcrsVal {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<CalmcrsVal> for u16 {
    #[inline(always)]
    fn from(variant: CalmcrsVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CalmcrsVal {
    type Ux = u16;
}
impl crate::IsEnum for CalmcrsVal {}
#[doc = "Field `CALMCRS_VAL` reader - Internal. Only to be used through TI provided API."]
pub type CalmcrsValR = crate::FieldReader<CalmcrsVal>;
impl CalmcrsValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CalmcrsVal> {
        match self.bits {
            65535 => Some(CalmcrsVal::Allones),
            0 => Some(CalmcrsVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == CalmcrsVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == CalmcrsVal::Allzeros
    }
}
#[doc = "Field `CALMCRS_VAL` writer - Internal. Only to be used through TI provided API."]
pub type CalmcrsValW<'a, REG> = crate::FieldWriter<'a, REG, 16, CalmcrsVal>;
impl<'a, REG> CalmcrsValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(CalmcrsVal::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(CalmcrsVal::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum CalmmidVal {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<CalmmidVal> for u16 {
    #[inline(always)]
    fn from(variant: CalmmidVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CalmmidVal {
    type Ux = u16;
}
impl crate::IsEnum for CalmmidVal {}
#[doc = "Field `CALMMID_VAL` reader - Internal. Only to be used through TI provided API."]
pub type CalmmidValR = crate::FieldReader<CalmmidVal>;
impl CalmmidValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CalmmidVal> {
        match self.bits {
            65535 => Some(CalmmidVal::Allones),
            0 => Some(CalmmidVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == CalmmidVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == CalmmidVal::Allzeros
    }
}
#[doc = "Field `CALMMID_VAL` writer - Internal. Only to be used through TI provided API."]
pub type CalmmidValW<'a, REG> = crate::FieldWriter<'a, REG, 16, CalmmidVal>;
impl<'a, REG> CalmmidValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(CalmmidVal::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(CalmmidVal::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn calmcrs_val(&self) -> CalmcrsValR {
        CalmcrsValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn calmmid_val(&self) -> CalmmidValR {
        CalmmidValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn calmcrs_val(&mut self) -> CalmcrsValW<CalmmidCalmcrsSpec> {
        CalmcrsValW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn calmmid_val(&mut self) -> CalmmidValW<CalmmidCalmcrsSpec> {
        CalmmidValW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`calmmid_calmcrs::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`calmmid_calmcrs::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CalmmidCalmcrsSpec;
impl crate::RegisterSpec for CalmmidCalmcrsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`calmmid_calmcrs::R`](R) reader structure"]
impl crate::Readable for CalmmidCalmcrsSpec {}
#[doc = "`write(|w| ..)` method takes [`calmmid_calmcrs::W`](W) writer structure"]
impl crate::Writable for CalmmidCalmcrsSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CALMMID_CALMCRS to value 0"]
impl crate::Resettable for CalmmidCalmcrsSpec {
    const RESET_VALUE: u32 = 0;
}
