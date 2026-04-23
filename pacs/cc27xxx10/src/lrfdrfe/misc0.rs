#[doc = "Register `MISC0` reader"]
pub type R = crate::R<Misc0Spec>;
#[doc = "Register `MISC0` writer"]
pub type W = crate::W<Misc0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dlyadd {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ckvd64_3Per = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Ckvd64_2Per = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ckvd64_1Per = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Ckvd64_0Per = 0,
}
impl From<Dlyadd> for u8 {
    #[inline(always)]
    fn from(variant: Dlyadd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dlyadd {
    type Ux = u8;
}
impl crate::IsEnum for Dlyadd {}
#[doc = "Field `DLYADD` reader - Internal. Only to be used through TI provided API."]
pub type DlyaddR = crate::FieldReader<Dlyadd>;
impl DlyaddR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dlyadd {
        match self.bits {
            3 => Dlyadd::Ckvd64_3Per,
            2 => Dlyadd::Ckvd64_2Per,
            1 => Dlyadd::Ckvd64_1Per,
            0 => Dlyadd::Ckvd64_0Per,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd64_3_per(&self) -> bool {
        *self == Dlyadd::Ckvd64_3Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd64_2_per(&self) -> bool {
        *self == Dlyadd::Ckvd64_2Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd64_1_per(&self) -> bool {
        *self == Dlyadd::Ckvd64_1Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd64_0_per(&self) -> bool {
        *self == Dlyadd::Ckvd64_0Per
    }
}
#[doc = "Field `DLYADD` writer - Internal. Only to be used through TI provided API."]
pub type DlyaddW<'a, REG> = crate::FieldWriter<'a, REG, 2, Dlyadd, crate::Safe>;
impl<'a, REG> DlyaddW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd64_3_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlyadd::Ckvd64_3Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd64_2_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlyadd::Ckvd64_2Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd64_1_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlyadd::Ckvd64_1Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd64_0_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlyadd::Ckvd64_0Per)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dlycanfine {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ckvd16_4Per = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Ckvd16_3Per = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ckvd16_2Per = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Ckvd16_1Per = 0,
}
impl From<Dlycanfine> for u8 {
    #[inline(always)]
    fn from(variant: Dlycanfine) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dlycanfine {
    type Ux = u8;
}
impl crate::IsEnum for Dlycanfine {}
#[doc = "Field `DLYCANFINE` reader - Internal. Only to be used through TI provided API."]
pub type DlycanfineR = crate::FieldReader<Dlycanfine>;
impl DlycanfineR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dlycanfine {
        match self.bits {
            3 => Dlycanfine::Ckvd16_4Per,
            2 => Dlycanfine::Ckvd16_3Per,
            1 => Dlycanfine::Ckvd16_2Per,
            0 => Dlycanfine::Ckvd16_1Per,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd16_4_per(&self) -> bool {
        *self == Dlycanfine::Ckvd16_4Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd16_3_per(&self) -> bool {
        *self == Dlycanfine::Ckvd16_3Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd16_2_per(&self) -> bool {
        *self == Dlycanfine::Ckvd16_2Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd16_1_per(&self) -> bool {
        *self == Dlycanfine::Ckvd16_1Per
    }
}
#[doc = "Field `DLYCANFINE` writer - Internal. Only to be used through TI provided API."]
pub type DlycanfineW<'a, REG> = crate::FieldWriter<'a, REG, 2, Dlycanfine, crate::Safe>;
impl<'a, REG> DlycanfineW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd16_4_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlycanfine::Ckvd16_4Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd16_3_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlycanfine::Ckvd16_3Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd16_2_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlycanfine::Ckvd16_2Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd16_1_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlycanfine::Ckvd16_1Per)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dlycancrs {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ckvd64_3Per = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Ckvd64_2Per = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ckvd64_1Per = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Ckvd64_0Per = 0,
}
impl From<Dlycancrs> for u8 {
    #[inline(always)]
    fn from(variant: Dlycancrs) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dlycancrs {
    type Ux = u8;
}
impl crate::IsEnum for Dlycancrs {}
#[doc = "Field `DLYCANCRS` reader - Internal. Only to be used through TI provided API."]
pub type DlycancrsR = crate::FieldReader<Dlycancrs>;
impl DlycancrsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dlycancrs {
        match self.bits {
            3 => Dlycancrs::Ckvd64_3Per,
            2 => Dlycancrs::Ckvd64_2Per,
            1 => Dlycancrs::Ckvd64_1Per,
            0 => Dlycancrs::Ckvd64_0Per,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd64_3_per(&self) -> bool {
        *self == Dlycancrs::Ckvd64_3Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd64_2_per(&self) -> bool {
        *self == Dlycancrs::Ckvd64_2Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd64_1_per(&self) -> bool {
        *self == Dlycancrs::Ckvd64_1Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd64_0_per(&self) -> bool {
        *self == Dlycancrs::Ckvd64_0Per
    }
}
#[doc = "Field `DLYCANCRS` writer - Internal. Only to be used through TI provided API."]
pub type DlycancrsW<'a, REG> = crate::FieldWriter<'a, REG, 2, Dlycancrs, crate::Safe>;
impl<'a, REG> DlycancrsW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd64_3_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlycancrs::Ckvd64_3Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd64_2_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlycancrs::Ckvd64_2Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd64_1_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlycancrs::Ckvd64_1Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd64_0_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlycancrs::Ckvd64_0Per)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dlyphvalid {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Noqual = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Qual = 0,
}
impl From<Dlyphvalid> for bool {
    #[inline(always)]
    fn from(variant: Dlyphvalid) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DLYPHVALID` reader - Internal. Only to be used through TI provided API."]
pub type DlyphvalidR = crate::BitReader<Dlyphvalid>;
impl DlyphvalidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dlyphvalid {
        match self.bits {
            true => Dlyphvalid::Noqual,
            false => Dlyphvalid::Qual,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_noqual(&self) -> bool {
        *self == Dlyphvalid::Noqual
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_qual(&self) -> bool {
        *self == Dlyphvalid::Qual
    }
}
#[doc = "Field `DLYPHVALID` writer - Internal. Only to be used through TI provided API."]
pub type DlyphvalidW<'a, REG> = crate::BitWriter<'a, REG, Dlyphvalid>;
impl<'a, REG> DlyphvalidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn noqual(self) -> &'a mut crate::W<REG> {
        self.variant(Dlyphvalid::Noqual)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn qual(self) -> &'a mut crate::W<REG> {
        self.variant(Dlyphvalid::Qual)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ckvdenfrc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ckvdenfrc> for bool {
    #[inline(always)]
    fn from(variant: Ckvdenfrc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CKVDENFRC` reader - Internal. Only to be used through TI provided API."]
pub type CkvdenfrcR = crate::BitReader<Ckvdenfrc>;
impl CkvdenfrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ckvdenfrc {
        match self.bits {
            true => Ckvdenfrc::En,
            false => Ckvdenfrc::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ckvdenfrc::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ckvdenfrc::Dis
    }
}
#[doc = "Field `CKVDENFRC` writer - Internal. Only to be used through TI provided API."]
pub type CkvdenfrcW<'a, REG> = crate::BitWriter<'a, REG, Ckvdenfrc>;
impl<'a, REG> CkvdenfrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ckvdenfrc::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ckvdenfrc::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dlysdm {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ckvd16_3Per = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Ckvd16_2Per = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ckvd16_1Per = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Ckvd16_0Per = 0,
}
impl From<Dlysdm> for u8 {
    #[inline(always)]
    fn from(variant: Dlysdm) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dlysdm {
    type Ux = u8;
}
impl crate::IsEnum for Dlysdm {}
#[doc = "Field `DLYSDM` reader - Internal. Only to be used through TI provided API."]
pub type DlysdmR = crate::FieldReader<Dlysdm>;
impl DlysdmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dlysdm {
        match self.bits {
            3 => Dlysdm::Ckvd16_3Per,
            2 => Dlysdm::Ckvd16_2Per,
            1 => Dlysdm::Ckvd16_1Per,
            0 => Dlysdm::Ckvd16_0Per,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd16_3_per(&self) -> bool {
        *self == Dlysdm::Ckvd16_3Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd16_2_per(&self) -> bool {
        *self == Dlysdm::Ckvd16_2Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd16_1_per(&self) -> bool {
        *self == Dlysdm::Ckvd16_1Per
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ckvd16_0_per(&self) -> bool {
        *self == Dlysdm::Ckvd16_0Per
    }
}
#[doc = "Field `DLYSDM` writer - Internal. Only to be used through TI provided API."]
pub type DlysdmW<'a, REG> = crate::FieldWriter<'a, REG, 2, Dlysdm, crate::Safe>;
impl<'a, REG> DlysdmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd16_3_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlysdm::Ckvd16_3Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd16_2_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlysdm::Ckvd16_2Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd16_1_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlysdm::Ckvd16_1Per)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvd16_0_per(self) -> &'a mut crate::W<REG> {
        self.variant(Dlysdm::Ckvd16_0Per)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sdmdem {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Sdmdem> for bool {
    #[inline(always)]
    fn from(variant: Sdmdem) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SDMDEM` reader - Internal. Only to be used through TI provided API."]
pub type SdmdemR = crate::BitReader<Sdmdem>;
impl SdmdemR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sdmdem {
        match self.bits {
            true => Sdmdem::En,
            false => Sdmdem::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Sdmdem::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Sdmdem::Dis
    }
}
#[doc = "Field `SDMDEM` writer - Internal. Only to be used through TI provided API."]
pub type SdmdemW<'a, REG> = crate::BitWriter<'a, REG, Sdmdem>;
impl<'a, REG> SdmdemW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Sdmdem::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Sdmdem::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tdcmsbcorr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Tdcmsbcorr> for bool {
    #[inline(always)]
    fn from(variant: Tdcmsbcorr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCMSBCORR` reader - Internal. Only to be used through TI provided API."]
pub type TdcmsbcorrR = crate::BitReader<Tdcmsbcorr>;
impl TdcmsbcorrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tdcmsbcorr {
        match self.bits {
            true => Tdcmsbcorr::En,
            false => Tdcmsbcorr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Tdcmsbcorr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Tdcmsbcorr::Dis
    }
}
#[doc = "Field `TDCMSBCORR` writer - Internal. Only to be used through TI provided API."]
pub type TdcmsbcorrW<'a, REG> = crate::BitWriter<'a, REG, Tdcmsbcorr>;
impl<'a, REG> TdcmsbcorrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcmsbcorr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcmsbcorr::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tdccalcorr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Tdccalcorr> for bool {
    #[inline(always)]
    fn from(variant: Tdccalcorr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCCALCORR` reader - Internal. Only to be used through TI provided API."]
pub type TdccalcorrR = crate::BitReader<Tdccalcorr>;
impl TdccalcorrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tdccalcorr {
        match self.bits {
            true => Tdccalcorr::En,
            false => Tdccalcorr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Tdccalcorr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Tdccalcorr::Dis
    }
}
#[doc = "Field `TDCCALCORR` writer - Internal. Only to be used through TI provided API."]
pub type TdccalcorrW<'a, REG> = crate::BitWriter<'a, REG, Tdccalcorr>;
impl<'a, REG> TdccalcorrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Tdccalcorr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Tdccalcorr::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phcpt {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Async = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sync = 0,
}
impl From<Phcpt> for bool {
    #[inline(always)]
    fn from(variant: Phcpt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PHCPT` reader - Internal. Only to be used through TI provided API."]
pub type PhcptR = crate::BitReader<Phcpt>;
impl PhcptR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Phcpt {
        match self.bits {
            true => Phcpt::Async,
            false => Phcpt::Sync,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_async(&self) -> bool {
        *self == Phcpt::Async
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sync(&self) -> bool {
        *self == Phcpt::Sync
    }
}
#[doc = "Field `PHCPT` writer - Internal. Only to be used through TI provided API."]
pub type PhcptW<'a, REG> = crate::BitWriter<'a, REG, Phcpt>;
impl<'a, REG> PhcptW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn async_(self) -> &'a mut crate::W<REG> {
        self.variant(Phcpt::Async)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sync(self) -> &'a mut crate::W<REG> {
        self.variant(Phcpt::Sync)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tdccalenhcfg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Maxoffset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Minoffset = 0,
}
impl From<Tdccalenhcfg> for bool {
    #[inline(always)]
    fn from(variant: Tdccalenhcfg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCCALENHCFG` reader - Internal. Only to be used through TI provided API."]
pub type TdccalenhcfgR = crate::BitReader<Tdccalenhcfg>;
impl TdccalenhcfgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tdccalenhcfg {
        match self.bits {
            true => Tdccalenhcfg::Maxoffset,
            false => Tdccalenhcfg::Minoffset,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_maxoffset(&self) -> bool {
        *self == Tdccalenhcfg::Maxoffset
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_minoffset(&self) -> bool {
        *self == Tdccalenhcfg::Minoffset
    }
}
#[doc = "Field `TDCCALENHCFG` writer - Internal. Only to be used through TI provided API."]
pub type TdccalenhcfgW<'a, REG> = crate::BitWriter<'a, REG, Tdccalenhcfg>;
impl<'a, REG> TdccalenhcfgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maxoffset(self) -> &'a mut crate::W<REG> {
        self.variant(Tdccalenhcfg::Maxoffset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn minoffset(self) -> &'a mut crate::W<REG> {
        self.variant(Tdccalenhcfg::Minoffset)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tdccalenhctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Tdccalenhctl> for bool {
    #[inline(always)]
    fn from(variant: Tdccalenhctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCCALENHCTL` reader - Internal. Only to be used through TI provided API."]
pub type TdccalenhctlR = crate::BitReader<Tdccalenhctl>;
impl TdccalenhctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tdccalenhctl {
        match self.bits {
            true => Tdccalenhctl::En,
            false => Tdccalenhctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Tdccalenhctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Tdccalenhctl::Dis
    }
}
#[doc = "Field `TDCCALENHCTL` writer - Internal. Only to be used through TI provided API."]
pub type TdccalenhctlW<'a, REG> = crate::BitWriter<'a, REG, Tdccalenhctl>;
impl<'a, REG> TdccalenhctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Tdccalenhctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Tdccalenhctl::Dis)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dlyadd(&self) -> DlyaddR {
        DlyaddR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dlycanfine(&self) -> DlycanfineR {
        DlycanfineR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dlycancrs(&self) -> DlycancrsR {
        DlycancrsR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dlyphvalid(&self) -> DlyphvalidR {
        DlyphvalidR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ckvdenfrc(&self) -> CkvdenfrcR {
        CkvdenfrcR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dlysdm(&self) -> DlysdmR {
        DlysdmR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sdmdem(&self) -> SdmdemR {
        SdmdemR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcmsbcorr(&self) -> TdcmsbcorrR {
        TdcmsbcorrR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdccalcorr(&self) -> TdccalcorrR {
        TdccalcorrR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phcpt(&self) -> PhcptR {
        PhcptR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdccalenhcfg(&self) -> TdccalenhcfgR {
        TdccalenhcfgR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdccalenhctl(&self) -> TdccalenhctlR {
        TdccalenhctlR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dlyadd(&mut self) -> DlyaddW<Misc0Spec> {
        DlyaddW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dlycanfine(&mut self) -> DlycanfineW<Misc0Spec> {
        DlycanfineW::new(self, 2)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dlycancrs(&mut self) -> DlycancrsW<Misc0Spec> {
        DlycancrsW::new(self, 4)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dlyphvalid(&mut self) -> DlyphvalidW<Misc0Spec> {
        DlyphvalidW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ckvdenfrc(&mut self) -> CkvdenfrcW<Misc0Spec> {
        CkvdenfrcW::new(self, 7)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dlysdm(&mut self) -> DlysdmW<Misc0Spec> {
        DlysdmW::new(self, 8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sdmdem(&mut self) -> SdmdemW<Misc0Spec> {
        SdmdemW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcmsbcorr(&mut self) -> TdcmsbcorrW<Misc0Spec> {
        TdcmsbcorrW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdccalcorr(&mut self) -> TdccalcorrW<Misc0Spec> {
        TdccalcorrW::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn phcpt(&mut self) -> PhcptW<Misc0Spec> {
        PhcptW::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdccalenhcfg(&mut self) -> TdccalenhcfgW<Misc0Spec> {
        TdccalenhcfgW::new(self, 14)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdccalenhctl(&mut self) -> TdccalenhctlW<Misc0Spec> {
        TdccalenhctlW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`misc0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`misc0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Misc0Spec;
impl crate::RegisterSpec for Misc0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`misc0::R`](R) reader structure"]
impl crate::Readable for Misc0Spec {}
#[doc = "`write(|w| ..)` method takes [`misc0::W`](W) writer structure"]
impl crate::Writable for Misc0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MISC0 to value 0"]
impl crate::Resettable for Misc0Spec {
    const RESET_VALUE: u32 = 0;
}
