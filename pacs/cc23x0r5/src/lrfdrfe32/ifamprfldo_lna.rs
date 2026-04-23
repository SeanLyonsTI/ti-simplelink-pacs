#[doc = "Register `IFAMPRFLDO_LNA` reader"]
pub type R = crate::R<IfamprfldoLnaSpec>;
#[doc = "Register `IFAMPRFLDO_LNA` writer"]
pub type W = crate::W<IfamprfldoLnaSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LnaEn {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<LnaEn> for bool {
    #[inline(always)]
    fn from(variant: LnaEn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LNA_EN` reader - Internal. Only to be used through TI provided API."]
pub type LnaEnR = crate::BitReader<LnaEn>;
impl LnaEnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> LnaEn {
        match self.bits {
            true => LnaEn::On,
            false => LnaEn::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == LnaEn::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == LnaEn::Off
    }
}
#[doc = "Field `LNA_EN` writer - Internal. Only to be used through TI provided API."]
pub type LnaEnW<'a, REG> = crate::BitWriter<'a, REG, LnaEn>;
impl<'a, REG> LnaEnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(LnaEn::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(LnaEn::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LnaIb {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<LnaIb> for u8 {
    #[inline(always)]
    fn from(variant: LnaIb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LnaIb {
    type Ux = u8;
}
impl crate::IsEnum for LnaIb {}
#[doc = "Field `LNA_IB` reader - Internal. Only to be used through TI provided API."]
pub type LnaIbR = crate::FieldReader<LnaIb>;
impl LnaIbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<LnaIb> {
        match self.bits {
            3 => Some(LnaIb::Max),
            0 => Some(LnaIb::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == LnaIb::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == LnaIb::Min
    }
}
#[doc = "Field `LNA_IB` writer - Internal. Only to be used through TI provided API."]
pub type LnaIbW<'a, REG> = crate::FieldWriter<'a, REG, 2, LnaIb>;
impl<'a, REG> LnaIbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(LnaIb::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(LnaIb::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LnaBias {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Int = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Bgap = 0,
}
impl From<LnaBias> for bool {
    #[inline(always)]
    fn from(variant: LnaBias) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LNA_BIAS` reader - Internal. Only to be used through TI provided API."]
pub type LnaBiasR = crate::BitReader<LnaBias>;
impl LnaBiasR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> LnaBias {
        match self.bits {
            true => LnaBias::Int,
            false => LnaBias::Bgap,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_int(&self) -> bool {
        *self == LnaBias::Int
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bgap(&self) -> bool {
        *self == LnaBias::Bgap
    }
}
#[doc = "Field `LNA_BIAS` writer - Internal. Only to be used through TI provided API."]
pub type LnaBiasW<'a, REG> = crate::BitWriter<'a, REG, LnaBias>;
impl<'a, REG> LnaBiasW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn int(self) -> &'a mut crate::W<REG> {
        self.variant(LnaBias::Int)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bgap(self) -> &'a mut crate::W<REG> {
        self.variant(LnaBias::Bgap)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LnaTrim {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<LnaTrim> for u8 {
    #[inline(always)]
    fn from(variant: LnaTrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LnaTrim {
    type Ux = u8;
}
impl crate::IsEnum for LnaTrim {}
#[doc = "Field `LNA_TRIM` reader - Internal. Only to be used through TI provided API."]
pub type LnaTrimR = crate::FieldReader<LnaTrim>;
impl LnaTrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<LnaTrim> {
        match self.bits {
            15 => Some(LnaTrim::Ones),
            0 => Some(LnaTrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == LnaTrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == LnaTrim::Zeros
    }
}
#[doc = "Field `LNA_TRIM` writer - Internal. Only to be used through TI provided API."]
pub type LnaTrimW<'a, REG> = crate::FieldWriter<'a, REG, 4, LnaTrim>;
impl<'a, REG> LnaTrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(LnaTrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(LnaTrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LnaSpare {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<LnaSpare> for u8 {
    #[inline(always)]
    fn from(variant: LnaSpare) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for LnaSpare {
    type Ux = u8;
}
impl crate::IsEnum for LnaSpare {}
#[doc = "Field `LNA_SPARE` reader - Internal. Only to be used through TI provided API."]
pub type LnaSpareR = crate::FieldReader<LnaSpare>;
impl LnaSpareR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<LnaSpare> {
        match self.bits {
            1 => Some(LnaSpare::En),
            0 => Some(LnaSpare::Dis),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == LnaSpare::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == LnaSpare::Dis
    }
}
#[doc = "Field `LNA_SPARE` writer - Internal. Only to be used through TI provided API."]
pub type LnaSpareW<'a, REG> = crate::FieldWriter<'a, REG, 8, LnaSpare>;
impl<'a, REG> LnaSpareW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(LnaSpare::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(LnaSpare::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfamprfldoIfamp {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<IfamprfldoIfamp> for bool {
    #[inline(always)]
    fn from(variant: IfamprfldoIfamp) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IFAMPRFLDO_IFAMP` reader - Internal. Only to be used through TI provided API."]
pub type IfamprfldoIfampR = crate::BitReader<IfamprfldoIfamp>;
impl IfamprfldoIfampR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> IfamprfldoIfamp {
        match self.bits {
            true => IfamprfldoIfamp::En,
            false => IfamprfldoIfamp::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == IfamprfldoIfamp::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == IfamprfldoIfamp::Dis
    }
}
#[doc = "Field `IFAMPRFLDO_IFAMP` writer - Internal. Only to be used through TI provided API."]
pub type IfamprfldoIfampW<'a, REG> = crate::BitWriter<'a, REG, IfamprfldoIfamp>;
impl<'a, REG> IfamprfldoIfampW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoIfamp::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoIfamp::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IfamprfldoIfampib {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Max = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<IfamprfldoIfampib> for u8 {
    #[inline(always)]
    fn from(variant: IfamprfldoIfampib) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for IfamprfldoIfampib {
    type Ux = u8;
}
impl crate::IsEnum for IfamprfldoIfampib {}
#[doc = "Field `IFAMPRFLDO_IFAMPIB` reader - Internal. Only to be used through TI provided API."]
pub type IfamprfldoIfampibR = crate::FieldReader<IfamprfldoIfampib>;
impl IfamprfldoIfampibR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<IfamprfldoIfampib> {
        match self.bits {
            7 => Some(IfamprfldoIfampib::Max),
            0 => Some(IfamprfldoIfampib::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == IfamprfldoIfampib::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == IfamprfldoIfampib::Min
    }
}
#[doc = "Field `IFAMPRFLDO_IFAMPIB` writer - Internal. Only to be used through TI provided API."]
pub type IfamprfldoIfampibW<'a, REG> = crate::FieldWriter<'a, REG, 3, IfamprfldoIfampib>;
impl<'a, REG> IfamprfldoIfampibW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoIfampib::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoIfampib::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IfamprfldoAafcap {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Max = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<IfamprfldoAafcap> for u8 {
    #[inline(always)]
    fn from(variant: IfamprfldoAafcap) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for IfamprfldoAafcap {
    type Ux = u8;
}
impl crate::IsEnum for IfamprfldoAafcap {}
#[doc = "Field `IFAMPRFLDO_AAFCAP` reader - Internal. Only to be used through TI provided API."]
pub type IfamprfldoAafcapR = crate::FieldReader<IfamprfldoAafcap>;
impl IfamprfldoAafcapR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<IfamprfldoAafcap> {
        match self.bits {
            15 => Some(IfamprfldoAafcap::Max),
            0 => Some(IfamprfldoAafcap::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == IfamprfldoAafcap::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == IfamprfldoAafcap::Min
    }
}
#[doc = "Field `IFAMPRFLDO_AAFCAP` writer - Internal. Only to be used through TI provided API."]
pub type IfamprfldoAafcapW<'a, REG> = crate::FieldWriter<'a, REG, 4, IfamprfldoAafcap>;
impl<'a, REG> IfamprfldoAafcapW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoAafcap::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoAafcap::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfamprfldoEn {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<IfamprfldoEn> for bool {
    #[inline(always)]
    fn from(variant: IfamprfldoEn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IFAMPRFLDO_EN` reader - Internal. Only to be used through TI provided API."]
pub type IfamprfldoEnR = crate::BitReader<IfamprfldoEn>;
impl IfamprfldoEnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> IfamprfldoEn {
        match self.bits {
            true => IfamprfldoEn::En,
            false => IfamprfldoEn::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == IfamprfldoEn::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == IfamprfldoEn::Dis
    }
}
#[doc = "Field `IFAMPRFLDO_EN` writer - Internal. Only to be used through TI provided API."]
pub type IfamprfldoEnW<'a, REG> = crate::BitWriter<'a, REG, IfamprfldoEn>;
impl<'a, REG> IfamprfldoEnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoEn::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoEn::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IfamprfldoTrim {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Bypass = 127,
    #[doc = "126: Internal. Only to be used through TI provided API."]
    Max = 126,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<IfamprfldoTrim> for u8 {
    #[inline(always)]
    fn from(variant: IfamprfldoTrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for IfamprfldoTrim {
    type Ux = u8;
}
impl crate::IsEnum for IfamprfldoTrim {}
#[doc = "Field `IFAMPRFLDO_TRIM` reader - Internal. Only to be used through TI provided API."]
pub type IfamprfldoTrimR = crate::FieldReader<IfamprfldoTrim>;
impl IfamprfldoTrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<IfamprfldoTrim> {
        match self.bits {
            127 => Some(IfamprfldoTrim::Bypass),
            126 => Some(IfamprfldoTrim::Max),
            0 => Some(IfamprfldoTrim::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bypass(&self) -> bool {
        *self == IfamprfldoTrim::Bypass
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == IfamprfldoTrim::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == IfamprfldoTrim::Min
    }
}
#[doc = "Field `IFAMPRFLDO_TRIM` writer - Internal. Only to be used through TI provided API."]
pub type IfamprfldoTrimW<'a, REG> = crate::FieldWriter<'a, REG, 7, IfamprfldoTrim>;
impl<'a, REG> IfamprfldoTrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bypass(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoTrim::Bypass)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoTrim::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(IfamprfldoTrim::Min)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lna_en(&self) -> LnaEnR {
        LnaEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lna_ib(&self) -> LnaIbR {
        LnaIbR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lna_bias(&self) -> LnaBiasR {
        LnaBiasR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lna_trim(&self) -> LnaTrimR {
        LnaTrimR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lna_spare(&self) -> LnaSpareR {
        LnaSpareR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamprfldo_ifamp(&self) -> IfamprfldoIfampR {
        IfamprfldoIfampR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamprfldo_ifampib(&self) -> IfamprfldoIfampibR {
        IfamprfldoIfampibR::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamprfldo_aafcap(&self) -> IfamprfldoAafcapR {
        IfamprfldoAafcapR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamprfldo_en(&self) -> IfamprfldoEnR {
        IfamprfldoEnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamprfldo_trim(&self) -> IfamprfldoTrimR {
        IfamprfldoTrimR::new(((self.bits >> 25) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lna_en(&mut self) -> LnaEnW<IfamprfldoLnaSpec> {
        LnaEnW::new(self, 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lna_ib(&mut self) -> LnaIbW<IfamprfldoLnaSpec> {
        LnaIbW::new(self, 1)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lna_bias(&mut self) -> LnaBiasW<IfamprfldoLnaSpec> {
        LnaBiasW::new(self, 3)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lna_trim(&mut self) -> LnaTrimW<IfamprfldoLnaSpec> {
        LnaTrimW::new(self, 4)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lna_spare(&mut self) -> LnaSpareW<IfamprfldoLnaSpec> {
        LnaSpareW::new(self, 8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamprfldo_ifamp(&mut self) -> IfamprfldoIfampW<IfamprfldoLnaSpec> {
        IfamprfldoIfampW::new(self, 16)
    }
    #[doc = "Bits 17:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamprfldo_ifampib(&mut self) -> IfamprfldoIfampibW<IfamprfldoLnaSpec> {
        IfamprfldoIfampibW::new(self, 17)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamprfldo_aafcap(&mut self) -> IfamprfldoAafcapW<IfamprfldoLnaSpec> {
        IfamprfldoAafcapW::new(self, 20)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamprfldo_en(&mut self) -> IfamprfldoEnW<IfamprfldoLnaSpec> {
        IfamprfldoEnW::new(self, 24)
    }
    #[doc = "Bits 25:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamprfldo_trim(&mut self) -> IfamprfldoTrimW<IfamprfldoLnaSpec> {
        IfamprfldoTrimW::new(self, 25)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifamprfldo_lna::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifamprfldo_lna::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IfamprfldoLnaSpec;
impl crate::RegisterSpec for IfamprfldoLnaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifamprfldo_lna::R`](R) reader structure"]
impl crate::Readable for IfamprfldoLnaSpec {}
#[doc = "`write(|w| ..)` method takes [`ifamprfldo_lna::W`](W) writer structure"]
impl crate::Writable for IfamprfldoLnaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IFAMPRFLDO_LNA to value 0"]
impl crate::Resettable for IfamprfldoLnaSpec {
    const RESET_VALUE: u32 = 0;
}
