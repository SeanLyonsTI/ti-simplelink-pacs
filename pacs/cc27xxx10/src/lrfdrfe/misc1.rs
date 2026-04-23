#[doc = "Register `MISC1` reader"]
pub type R = crate::R<Misc1Spec>;
#[doc = "Register `MISC1` writer"]
pub type W = crate::W<Misc1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sdmoovr {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Allones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Sdmoovr> for u8 {
    #[inline(always)]
    fn from(variant: Sdmoovr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sdmoovr {
    type Ux = u8;
}
impl crate::IsEnum for Sdmoovr {}
#[doc = "Field `SDMOOVR` reader - Internal. Only to be used through TI provided API."]
pub type SdmoovrR = crate::FieldReader<Sdmoovr>;
impl SdmoovrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sdmoovr> {
        match self.bits {
            7 => Some(Sdmoovr::Allones),
            0 => Some(Sdmoovr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Sdmoovr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Sdmoovr::Allzeros
    }
}
#[doc = "Field `SDMOOVR` writer - Internal. Only to be used through TI provided API."]
pub type SdmoovrW<'a, REG> = crate::FieldWriter<'a, REG, 3, Sdmoovr>;
impl<'a, REG> SdmoovrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Sdmoovr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Sdmoovr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sdmoovrctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Sdmoovrctl> for bool {
    #[inline(always)]
    fn from(variant: Sdmoovrctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SDMOOVRCTL` reader - Internal. Only to be used through TI provided API."]
pub type SdmoovrctlR = crate::BitReader<Sdmoovrctl>;
impl SdmoovrctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sdmoovrctl {
        match self.bits {
            true => Sdmoovrctl::En,
            false => Sdmoovrctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Sdmoovrctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Sdmoovrctl::Dis
    }
}
#[doc = "Field `SDMOOVRCTL` writer - Internal. Only to be used through TI provided API."]
pub type SdmoovrctlW<'a, REG> = crate::BitWriter<'a, REG, Sdmoovrctl>;
impl<'a, REG> SdmoovrctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Sdmoovrctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Sdmoovrctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phinit {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Unknown = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Known = 0,
}
impl From<Phinit> for bool {
    #[inline(always)]
    fn from(variant: Phinit) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PHINIT` reader - Internal. Only to be used through TI provided API."]
pub type PhinitR = crate::BitReader<Phinit>;
impl PhinitR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Phinit {
        match self.bits {
            true => Phinit::Unknown,
            false => Phinit::Known,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_unknown(&self) -> bool {
        *self == Phinit::Unknown
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_known(&self) -> bool {
        *self == Phinit::Known
    }
}
#[doc = "Field `PHINIT` writer - Internal. Only to be used through TI provided API."]
pub type PhinitW<'a, REG> = crate::BitWriter<'a, REG, Phinit>;
impl<'a, REG> PhinitW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn unknown(self) -> &'a mut crate::W<REG> {
        self.variant(Phinit::Unknown)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn known(self) -> &'a mut crate::W<REG> {
        self.variant(Phinit::Known)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tdcinlctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Tdcinlctl> for bool {
    #[inline(always)]
    fn from(variant: Tdcinlctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCINLCTL` reader - Internal. Only to be used through TI provided API."]
pub type TdcinlctlR = crate::BitReader<Tdcinlctl>;
impl TdcinlctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tdcinlctl {
        match self.bits {
            true => Tdcinlctl::En,
            false => Tdcinlctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Tdcinlctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Tdcinlctl::Dis
    }
}
#[doc = "Field `TDCINLCTL` writer - Internal. Only to be used through TI provided API."]
pub type TdcinlctlW<'a, REG> = crate::BitWriter<'a, REG, Tdcinlctl>;
impl<'a, REG> TdcinlctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcinlctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcinlctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Tdcinl {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Ones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Tdcinl> for u8 {
    #[inline(always)]
    fn from(variant: Tdcinl) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Tdcinl {
    type Ux = u8;
}
impl crate::IsEnum for Tdcinl {}
#[doc = "Field `TDCINL` reader - Internal. Only to be used through TI provided API."]
pub type TdcinlR = crate::FieldReader<Tdcinl>;
impl TdcinlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Tdcinl> {
        match self.bits {
            63 => Some(Tdcinl::Ones),
            0 => Some(Tdcinl::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Tdcinl::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Tdcinl::Zeros
    }
}
#[doc = "Field `TDCINL` writer - Internal. Only to be used through TI provided API."]
pub type TdcinlW<'a, REG> = crate::FieldWriter<'a, REG, 6, Tdcinl>;
impl<'a, REG> TdcinlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcinl::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcinl::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fcdemupd {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    SdmXorPhErr = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Sdm = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    PhErr = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Default = 0,
}
impl From<Fcdemupd> for u8 {
    #[inline(always)]
    fn from(variant: Fcdemupd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Fcdemupd {
    type Ux = u8;
}
impl crate::IsEnum for Fcdemupd {}
#[doc = "Field `FCDEMUPD` reader - Internal. Only to be used through TI provided API."]
pub type FcdemupdR = crate::FieldReader<Fcdemupd>;
impl FcdemupdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fcdemupd {
        match self.bits {
            3 => Fcdemupd::SdmXorPhErr,
            2 => Fcdemupd::Sdm,
            1 => Fcdemupd::PhErr,
            0 => Fcdemupd::Default,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sdm_xor_ph_err(&self) -> bool {
        *self == Fcdemupd::SdmXorPhErr
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sdm(&self) -> bool {
        *self == Fcdemupd::Sdm
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ph_err(&self) -> bool {
        *self == Fcdemupd::PhErr
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_default(&self) -> bool {
        *self == Fcdemupd::Default
    }
}
#[doc = "Field `FCDEMUPD` writer - Internal. Only to be used through TI provided API."]
pub type FcdemupdW<'a, REG> = crate::FieldWriter<'a, REG, 2, Fcdemupd, crate::Safe>;
impl<'a, REG> FcdemupdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sdm_xor_ph_err(self) -> &'a mut crate::W<REG> {
        self.variant(Fcdemupd::SdmXorPhErr)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sdm(self) -> &'a mut crate::W<REG> {
        self.variant(Fcdemupd::Sdm)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ph_err(self) -> &'a mut crate::W<REG> {
        self.variant(Fcdemupd::PhErr)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn default(self) -> &'a mut crate::W<REG> {
        self.variant(Fcdemupd::Default)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fcdemclk {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ckvd64 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Ckcd16 = 0,
}
impl From<Fcdemclk> for bool {
    #[inline(always)]
    fn from(variant: Fcdemclk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FCDEMCLK` reader - Internal. Only to be used through TI provided API."]
pub type FcdemclkR = crate::BitReader<Fcdemclk>;
impl FcdemclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fcdemclk {
        match self.bits {
            true => Fcdemclk::Ckvd64,
            false => Fcdemclk::Ckcd16,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd64(&self) -> bool {
        *self == Fcdemclk::Ckvd64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckcd16(&self) -> bool {
        *self == Fcdemclk::Ckcd16
    }
}
#[doc = "Field `FCDEMCLK` writer - Internal. Only to be used through TI provided API."]
pub type FcdemclkW<'a, REG> = crate::BitWriter<'a, REG, Fcdemclk>;
impl<'a, REG> FcdemclkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd64(self) -> &'a mut crate::W<REG> {
        self.variant(Fcdemclk::Ckvd64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckcd16(self) -> &'a mut crate::W<REG> {
        self.variant(Fcdemclk::Ckcd16)
    }
}
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sdmoovr(&self) -> SdmoovrR {
        SdmoovrR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sdmoovrctl(&self) -> SdmoovrctlR {
        SdmoovrctlR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phinit(&self) -> PhinitR {
        PhinitR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcinlctl(&self) -> TdcinlctlR {
        TdcinlctlR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcinl(&self) -> TdcinlR {
        TdcinlR::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fcdemupd(&self) -> FcdemupdR {
        FcdemupdR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fcdemclk(&self) -> FcdemclkR {
        FcdemclkR::new(((self.bits >> 14) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sdmoovr(&mut self) -> SdmoovrW<Misc1Spec> {
        SdmoovrW::new(self, 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sdmoovrctl(&mut self) -> SdmoovrctlW<Misc1Spec> {
        SdmoovrctlW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phinit(&mut self) -> PhinitW<Misc1Spec> {
        PhinitW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcinlctl(&mut self) -> TdcinlctlW<Misc1Spec> {
        TdcinlctlW::new(self, 5)
    }
    #[doc = "Bits 6:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcinl(&mut self) -> TdcinlW<Misc1Spec> {
        TdcinlW::new(self, 6)
    }
    #[doc = "Bits 12:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fcdemupd(&mut self) -> FcdemupdW<Misc1Spec> {
        FcdemupdW::new(self, 12)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fcdemclk(&mut self) -> FcdemclkW<Misc1Spec> {
        FcdemclkW::new(self, 14)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`misc1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`misc1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Misc1Spec;
impl crate::RegisterSpec for Misc1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`misc1::R`](R) reader structure"]
impl crate::Readable for Misc1Spec {}
#[doc = "`write(|w| ..)` method takes [`misc1::W`](W) writer structure"]
impl crate::Writable for Misc1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MISC1 to value 0"]
impl crate::Resettable for Misc1Spec {
    const RESET_VALUE: u32 = 0;
}
