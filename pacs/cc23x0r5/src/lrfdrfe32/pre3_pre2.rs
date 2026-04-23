#[doc = "Register `PRE3_PRE2` reader"]
pub type R = crate::R<Pre3Pre2Spec>;
#[doc = "Register `PRE3_PRE2` writer"]
pub type W = crate::W<Pre3Pre2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fsmdiv {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Fsmdiv> for u8 {
    #[inline(always)]
    fn from(variant: Fsmdiv) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Fsmdiv {
    type Ux = u8;
}
impl crate::IsEnum for Fsmdiv {}
#[doc = "Field `FSMDIV` reader - Internal. Only to be used through TI provided API."]
pub type FsmdivR = crate::FieldReader<Fsmdiv>;
impl FsmdivR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Fsmdiv> {
        match self.bits {
            63 => Some(Fsmdiv::Allones),
            0 => Some(Fsmdiv::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Fsmdiv::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Fsmdiv::Allzeros
    }
}
#[doc = "Field `FSMDIV` writer - Internal. Only to be used through TI provided API."]
pub type FsmdivW<'a, REG> = crate::FieldWriter<'a, REG, 6, Fsmdiv>;
impl<'a, REG> FsmdivW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Fsmdiv::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Fsmdiv::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Crscaldiv {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Crscaldiv> for u8 {
    #[inline(always)]
    fn from(variant: Crscaldiv) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Crscaldiv {
    type Ux = u8;
}
impl crate::IsEnum for Crscaldiv {}
#[doc = "Field `CRSCALDIV` reader - Internal. Only to be used through TI provided API."]
pub type CrscaldivR = crate::FieldReader<Crscaldiv>;
impl CrscaldivR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Crscaldiv> {
        match self.bits {
            63 => Some(Crscaldiv::Allones),
            0 => Some(Crscaldiv::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Crscaldiv::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Crscaldiv::Allzeros
    }
}
#[doc = "Field `CRSCALDIV` writer - Internal. Only to be used through TI provided API."]
pub type CrscaldivW<'a, REG> = crate::FieldWriter<'a, REG, 6, Crscaldiv>;
impl<'a, REG> CrscaldivW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Crscaldiv::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Crscaldiv::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Midcaldivlsb {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Midcaldivlsb> for u8 {
    #[inline(always)]
    fn from(variant: Midcaldivlsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Midcaldivlsb {
    type Ux = u8;
}
impl crate::IsEnum for Midcaldivlsb {}
#[doc = "Field `MIDCALDIVLSB` reader - Internal. Only to be used through TI provided API."]
pub type MidcaldivlsbR = crate::FieldReader<Midcaldivlsb>;
impl MidcaldivlsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Midcaldivlsb> {
        match self.bits {
            15 => Some(Midcaldivlsb::Allones),
            0 => Some(Midcaldivlsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Midcaldivlsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Midcaldivlsb::Allzeros
    }
}
#[doc = "Field `MIDCALDIVLSB` writer - Internal. Only to be used through TI provided API."]
pub type MidcaldivlsbW<'a, REG> = crate::FieldWriter<'a, REG, 4, Midcaldivlsb>;
impl<'a, REG> MidcaldivlsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Midcaldivlsb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Midcaldivlsb::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Midcaldivmsb {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Midcaldivmsb> for u8 {
    #[inline(always)]
    fn from(variant: Midcaldivmsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Midcaldivmsb {
    type Ux = u8;
}
impl crate::IsEnum for Midcaldivmsb {}
#[doc = "Field `MIDCALDIVMSB` reader - Internal. Only to be used through TI provided API."]
pub type MidcaldivmsbR = crate::FieldReader<Midcaldivmsb>;
impl MidcaldivmsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Midcaldivmsb> {
        match self.bits {
            31 => Some(Midcaldivmsb::Allones),
            0 => Some(Midcaldivmsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Midcaldivmsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Midcaldivmsb::Allzeros
    }
}
#[doc = "Field `MIDCALDIVMSB` writer - Internal. Only to be used through TI provided API."]
pub type MidcaldivmsbW<'a, REG> = crate::FieldWriter<'a, REG, 5, Midcaldivmsb>;
impl<'a, REG> MidcaldivmsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Midcaldivmsb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Midcaldivmsb::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Finecaldiv {
    #[doc = "2047: Internal. Only to be used through TI provided API."]
    Allones = 2047,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Finecaldiv> for u16 {
    #[inline(always)]
    fn from(variant: Finecaldiv) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Finecaldiv {
    type Ux = u16;
}
impl crate::IsEnum for Finecaldiv {}
#[doc = "Field `FINECALDIV` reader - Internal. Only to be used through TI provided API."]
pub type FinecaldivR = crate::FieldReader<Finecaldiv>;
impl FinecaldivR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Finecaldiv> {
        match self.bits {
            2047 => Some(Finecaldiv::Allones),
            0 => Some(Finecaldiv::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Finecaldiv::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Finecaldiv::Allzeros
    }
}
#[doc = "Field `FINECALDIV` writer - Internal. Only to be used through TI provided API."]
pub type FinecaldivW<'a, REG> = crate::FieldWriter<'a, REG, 11, Finecaldiv>;
impl<'a, REG> FinecaldivW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Finecaldiv::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Finecaldiv::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fsmdiv(&self) -> FsmdivR {
        FsmdivR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn crscaldiv(&self) -> CrscaldivR {
        CrscaldivR::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn midcaldivlsb(&self) -> MidcaldivlsbR {
        MidcaldivlsbR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn midcaldivmsb(&self) -> MidcaldivmsbR {
        MidcaldivmsbR::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 21:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn finecaldiv(&self) -> FinecaldivR {
        FinecaldivR::new(((self.bits >> 21) & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fsmdiv(&mut self) -> FsmdivW<Pre3Pre2Spec> {
        FsmdivW::new(self, 0)
    }
    #[doc = "Bits 6:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn crscaldiv(&mut self) -> CrscaldivW<Pre3Pre2Spec> {
        CrscaldivW::new(self, 6)
    }
    #[doc = "Bits 12:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn midcaldivlsb(&mut self) -> MidcaldivlsbW<Pre3Pre2Spec> {
        MidcaldivlsbW::new(self, 12)
    }
    #[doc = "Bits 16:20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn midcaldivmsb(&mut self) -> MidcaldivmsbW<Pre3Pre2Spec> {
        MidcaldivmsbW::new(self, 16)
    }
    #[doc = "Bits 21:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn finecaldiv(&mut self) -> FinecaldivW<Pre3Pre2Spec> {
        FinecaldivW::new(self, 21)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pre3_pre2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pre3_pre2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pre3Pre2Spec;
impl crate::RegisterSpec for Pre3Pre2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pre3_pre2::R`](R) reader structure"]
impl crate::Readable for Pre3Pre2Spec {}
#[doc = "`write(|w| ..)` method takes [`pre3_pre2::W`](W) writer structure"]
impl crate::Writable for Pre3Pre2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PRE3_PRE2 to value 0"]
impl crate::Resettable for Pre3Pre2Spec {
    const RESET_VALUE: u32 = 0;
}
