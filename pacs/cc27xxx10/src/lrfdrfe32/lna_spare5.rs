#[doc = "Register `LNA_SPARE5` reader"]
pub type R = crate::R<LnaSpare5Spec>;
#[doc = "Register `LNA_SPARE5` writer"]
pub type W = crate::W<LnaSpare5Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u16 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u16;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            65535 => Some(Val::Allones),
            0 => Some(Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Val::Allzeros
    }
}
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 16, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum En {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<En> for bool {
    #[inline(always)]
    fn from(variant: En) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EN` reader - Internal. Only to be used through TI provided API."]
pub type EnR = crate::BitReader<En>;
impl EnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> En {
        match self.bits {
            true => En::On,
            false => En::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == En::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == En::Off
    }
}
#[doc = "Field `EN` writer - Internal. Only to be used through TI provided API."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG, En>;
impl<'a, REG> EnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(En::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(En::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ib {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Ib> for u8 {
    #[inline(always)]
    fn from(variant: Ib) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ib {
    type Ux = u8;
}
impl crate::IsEnum for Ib {}
#[doc = "Field `IB` reader - Internal. Only to be used through TI provided API."]
pub type IbR = crate::FieldReader<Ib>;
impl IbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ib> {
        match self.bits {
            3 => Some(Ib::Max),
            0 => Some(Ib::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Ib::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Ib::Min
    }
}
#[doc = "Field `IB` writer - Internal. Only to be used through TI provided API."]
pub type IbW<'a, REG> = crate::FieldWriter<'a, REG, 2, Ib>;
impl<'a, REG> IbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Ib::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Ib::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mixcap {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mixcap> for bool {
    #[inline(always)]
    fn from(variant: Mixcap) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MIXCAP` reader - Internal. Only to be used through TI provided API."]
pub type MixcapR = crate::BitReader<Mixcap>;
impl MixcapR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mixcap {
        match self.bits {
            true => Mixcap::En,
            false => Mixcap::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mixcap::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mixcap::Dis
    }
}
#[doc = "Field `MIXCAP` writer - Internal. Only to be used through TI provided API."]
pub type MixcapW<'a, REG> = crate::BitWriter<'a, REG, Mixcap>;
impl<'a, REG> MixcapW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mixcap::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mixcap::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trim {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Trim> for u8 {
    #[inline(always)]
    fn from(variant: Trim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trim {
    type Ux = u8;
}
impl crate::IsEnum for Trim {}
#[doc = "Field `TRIM` reader - Internal. Only to be used through TI provided API."]
pub type TrimR = crate::FieldReader<Trim>;
impl TrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trim> {
        match self.bits {
            15 => Some(Trim::Ones),
            0 => Some(Trim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Trim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Trim::Zeros
    }
}
#[doc = "Field `TRIM` writer - Internal. Only to be used through TI provided API."]
pub type TrimW<'a, REG> = crate::FieldWriter<'a, REG, 4, Trim>;
impl<'a, REG> TrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Trim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Trim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ldoatst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ldoatst> for bool {
    #[inline(always)]
    fn from(variant: Ldoatst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LDOATST` reader - Internal. Only to be used through TI provided API."]
pub type LdoatstR = crate::BitReader<Ldoatst>;
impl LdoatstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ldoatst {
        match self.bits {
            true => Ldoatst::En,
            false => Ldoatst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ldoatst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ldoatst::Dis
    }
}
#[doc = "Field `LDOATST` writer - Internal. Only to be used through TI provided API."]
pub type LdoatstW<'a, REG> = crate::BitWriter<'a, REG, Ldoatst>;
impl<'a, REG> LdoatstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ldoatst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ldoatst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ldoitst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ldoitst> for bool {
    #[inline(always)]
    fn from(variant: Ldoitst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LDOITST` reader - Internal. Only to be used through TI provided API."]
pub type LdoitstR = crate::BitReader<Ldoitst>;
impl LdoitstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ldoitst {
        match self.bits {
            true => Ldoitst::En,
            false => Ldoitst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ldoitst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ldoitst::Dis
    }
}
#[doc = "Field `LDOITST` writer - Internal. Only to be used through TI provided API."]
pub type LdoitstW<'a, REG> = crate::BitWriter<'a, REG, Ldoitst>;
impl<'a, REG> LdoitstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ldoitst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ldoitst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mixatst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mixatst> for bool {
    #[inline(always)]
    fn from(variant: Mixatst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MIXATST` reader - Internal. Only to be used through TI provided API."]
pub type MixatstR = crate::BitReader<Mixatst>;
impl MixatstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mixatst {
        match self.bits {
            true => Mixatst::En,
            false => Mixatst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mixatst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mixatst::Dis
    }
}
#[doc = "Field `MIXATST` writer - Internal. Only to be used through TI provided API."]
pub type MixatstW<'a, REG> = crate::BitWriter<'a, REG, Mixatst>;
impl<'a, REG> MixatstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mixatst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mixatst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pa20dbmatst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pa20dbmatst> for bool {
    #[inline(always)]
    fn from(variant: Pa20dbmatst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PA20DBMATST` reader - Internal. Only to be used through TI provided API."]
pub type Pa20dbmatstR = crate::BitReader<Pa20dbmatst>;
impl Pa20dbmatstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pa20dbmatst {
        match self.bits {
            true => Pa20dbmatst::En,
            false => Pa20dbmatst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pa20dbmatst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pa20dbmatst::Dis
    }
}
#[doc = "Field `PA20DBMATST` writer - Internal. Only to be used through TI provided API."]
pub type Pa20dbmatstW<'a, REG> = crate::BitWriter<'a, REG, Pa20dbmatst>;
impl<'a, REG> Pa20dbmatstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pa20dbmatst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pa20dbmatst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pa20dbmatstsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Second = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    First = 0,
}
impl From<Pa20dbmatstsel> for bool {
    #[inline(always)]
    fn from(variant: Pa20dbmatstsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PA20DBMATSTSEL` reader - Internal. Only to be used through TI provided API."]
pub type Pa20dbmatstselR = crate::BitReader<Pa20dbmatstsel>;
impl Pa20dbmatstselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pa20dbmatstsel {
        match self.bits {
            true => Pa20dbmatstsel::Second,
            false => Pa20dbmatstsel::First,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_second(&self) -> bool {
        *self == Pa20dbmatstsel::Second
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_first(&self) -> bool {
        *self == Pa20dbmatstsel::First
    }
}
#[doc = "Field `PA20DBMATSTSEL` writer - Internal. Only to be used through TI provided API."]
pub type Pa20dbmatstselW<'a, REG> = crate::BitWriter<'a, REG, Pa20dbmatstsel>;
impl<'a, REG> Pa20dbmatstselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn second(self) -> &'a mut crate::W<REG> {
        self.variant(Pa20dbmatstsel::Second)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn first(self) -> &'a mut crate::W<REG> {
        self.variant(Pa20dbmatstsel::First)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Spare> for u8 {
    #[inline(always)]
    fn from(variant: Spare) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare {
    type Ux = u8;
}
impl crate::IsEnum for Spare {}
#[doc = "Field `SPARE` reader - Internal. Only to be used through TI provided API."]
pub type SpareR = crate::FieldReader<Spare>;
impl SpareR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare> {
        match self.bits {
            1 => Some(Spare::En),
            0 => Some(Spare::Dis),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Spare::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Spare::Dis
    }
}
#[doc = "Field `SPARE` writer - Internal. Only to be used through TI provided API."]
pub type SpareW<'a, REG> = crate::FieldWriter<'a, REG, 3, Spare>;
impl<'a, REG> SpareW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Spare::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Spare::Dis)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ib(&self) -> IbR {
        IbR::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mixcap(&self) -> MixcapR {
        MixcapR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trim(&self) -> TrimR {
        TrimR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldoatst(&self) -> LdoatstR {
        LdoatstR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldoitst(&self) -> LdoitstR {
        LdoitstR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mixatst(&self) -> MixatstR {
        MixatstR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa20dbmatst(&self) -> Pa20dbmatstR {
        Pa20dbmatstR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa20dbmatstsel(&self) -> Pa20dbmatstselR {
        Pa20dbmatstselR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare(&self) -> SpareR {
        SpareR::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<LnaSpare5Spec> {
        ValW::new(self, 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<LnaSpare5Spec> {
        EnW::new(self, 16)
    }
    #[doc = "Bits 17:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ib(&mut self) -> IbW<LnaSpare5Spec> {
        IbW::new(self, 17)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mixcap(&mut self) -> MixcapW<LnaSpare5Spec> {
        MixcapW::new(self, 19)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trim(&mut self) -> TrimW<LnaSpare5Spec> {
        TrimW::new(self, 20)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ldoatst(&mut self) -> LdoatstW<LnaSpare5Spec> {
        LdoatstW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ldoitst(&mut self) -> LdoitstW<LnaSpare5Spec> {
        LdoitstW::new(self, 25)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mixatst(&mut self) -> MixatstW<LnaSpare5Spec> {
        MixatstW::new(self, 26)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa20dbmatst(&mut self) -> Pa20dbmatstW<LnaSpare5Spec> {
        Pa20dbmatstW::new(self, 27)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa20dbmatstsel(&mut self) -> Pa20dbmatstselW<LnaSpare5Spec> {
        Pa20dbmatstselW::new(self, 28)
    }
    #[doc = "Bits 29:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare(&mut self) -> SpareW<LnaSpare5Spec> {
        SpareW::new(self, 29)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lna_spare5::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lna_spare5::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LnaSpare5Spec;
impl crate::RegisterSpec for LnaSpare5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lna_spare5::R`](R) reader structure"]
impl crate::Readable for LnaSpare5Spec {}
#[doc = "`write(|w| ..)` method takes [`lna_spare5::W`](W) writer structure"]
impl crate::Writable for LnaSpare5Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LNA_SPARE5 to value 0"]
impl crate::Resettable for LnaSpare5Spec {
    const RESET_VALUE: u32 = 0;
}
