#[doc = "Register `DCOOVR0` reader"]
pub type R = crate::R<Dcoovr0Spec>;
#[doc = "Register `DCOOVR0` writer"]
pub type W = crate::W<Dcoovr0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crsctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Crsctl> for bool {
    #[inline(always)]
    fn from(variant: Crsctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CRSCTL` reader - Internal. Only to be used through TI provided API."]
pub type CrsctlR = crate::BitReader<Crsctl>;
impl CrsctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Crsctl {
        match self.bits {
            true => Crsctl::En,
            false => Crsctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Crsctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Crsctl::Dis
    }
}
#[doc = "Field `CRSCTL` writer - Internal. Only to be used through TI provided API."]
pub type CrsctlW<'a, REG> = crate::BitWriter<'a, REG, Crsctl>;
impl<'a, REG> CrsctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Crsctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Crsctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Midctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Midctl> for bool {
    #[inline(always)]
    fn from(variant: Midctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MIDCTL` reader - Internal. Only to be used through TI provided API."]
pub type MidctlR = crate::BitReader<Midctl>;
impl MidctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Midctl {
        match self.bits {
            true => Midctl::En,
            false => Midctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Midctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Midctl::Dis
    }
}
#[doc = "Field `MIDCTL` writer - Internal. Only to be used through TI provided API."]
pub type MidctlW<'a, REG> = crate::BitWriter<'a, REG, Midctl>;
impl<'a, REG> MidctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Midctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Midctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sdmictl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Sdmictl> for bool {
    #[inline(always)]
    fn from(variant: Sdmictl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SDMICTL` reader - Internal. Only to be used through TI provided API."]
pub type SdmictlR = crate::BitReader<Sdmictl>;
impl SdmictlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sdmictl {
        match self.bits {
            true => Sdmictl::En,
            false => Sdmictl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Sdmictl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Sdmictl::Dis
    }
}
#[doc = "Field `SDMICTL` writer - Internal. Only to be used through TI provided API."]
pub type SdmictlW<'a, REG> = crate::BitWriter<'a, REG, Sdmictl>;
impl<'a, REG> SdmictlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Sdmictl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Sdmictl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finectl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Finectl> for bool {
    #[inline(always)]
    fn from(variant: Finectl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FINECTL` reader - Internal. Only to be used through TI provided API."]
pub type FinectlR = crate::BitReader<Finectl>;
impl FinectlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Finectl {
        match self.bits {
            true => Finectl::En,
            false => Finectl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Finectl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Finectl::Dis
    }
}
#[doc = "Field `FINECTL` writer - Internal. Only to be used through TI provided API."]
pub type FinectlW<'a, REG> = crate::BitWriter<'a, REG, Finectl>;
impl<'a, REG> FinectlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Finectl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Finectl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Crscode {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Crscode> for u8 {
    #[inline(always)]
    fn from(variant: Crscode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Crscode {
    type Ux = u8;
}
impl crate::IsEnum for Crscode {}
#[doc = "Field `CRSCODE` reader - Internal. Only to be used through TI provided API."]
pub type CrscodeR = crate::FieldReader<Crscode>;
impl CrscodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Crscode> {
        match self.bits {
            15 => Some(Crscode::Allones),
            0 => Some(Crscode::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Crscode::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Crscode::Allzeros
    }
}
#[doc = "Field `CRSCODE` writer - Internal. Only to be used through TI provided API."]
pub type CrscodeW<'a, REG> = crate::FieldWriter<'a, REG, 4, Crscode>;
impl<'a, REG> CrscodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Crscode::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Crscode::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Midcode {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Midcode> for u8 {
    #[inline(always)]
    fn from(variant: Midcode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Midcode {
    type Ux = u8;
}
impl crate::IsEnum for Midcode {}
#[doc = "Field `MIDCODE` reader - Internal. Only to be used through TI provided API."]
pub type MidcodeR = crate::FieldReader<Midcode>;
impl MidcodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Midcode> {
        match self.bits {
            63 => Some(Midcode::Allones),
            0 => Some(Midcode::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Midcode::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Midcode::Allzeros
    }
}
#[doc = "Field `MIDCODE` writer - Internal. Only to be used through TI provided API."]
pub type MidcodeW<'a, REG> = crate::FieldWriter<'a, REG, 6, Midcode>;
impl<'a, REG> MidcodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Midcode::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Midcode::Allzeros)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn crsctl(&self) -> CrsctlR {
        CrsctlR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn midctl(&self) -> MidctlR {
        MidctlR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sdmictl(&self) -> SdmictlR {
        SdmictlR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn finectl(&self) -> FinectlR {
        FinectlR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn crscode(&self) -> CrscodeR {
        CrscodeR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn midcode(&self) -> MidcodeR {
        MidcodeR::new(((self.bits >> 8) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn crsctl(&mut self) -> CrsctlW<Dcoovr0Spec> {
        CrsctlW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn midctl(&mut self) -> MidctlW<Dcoovr0Spec> {
        MidctlW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sdmictl(&mut self) -> SdmictlW<Dcoovr0Spec> {
        SdmictlW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn finectl(&mut self) -> FinectlW<Dcoovr0Spec> {
        FinectlW::new(self, 3)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn crscode(&mut self) -> CrscodeW<Dcoovr0Spec> {
        CrscodeW::new(self, 4)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn midcode(&mut self) -> MidcodeW<Dcoovr0Spec> {
        MidcodeW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoovr0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoovr0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dcoovr0Spec;
impl crate::RegisterSpec for Dcoovr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcoovr0::R`](R) reader structure"]
impl crate::Readable for Dcoovr0Spec {}
#[doc = "`write(|w| ..)` method takes [`dcoovr0::W`](W) writer structure"]
impl crate::Writable for Dcoovr0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DCOOVR0 to value 0"]
impl crate::Resettable for Dcoovr0Spec {
    const RESET_VALUE: u32 = 0;
}
