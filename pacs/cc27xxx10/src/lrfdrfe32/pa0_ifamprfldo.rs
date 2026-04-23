#[doc = "Register `PA0_IFAMPRFLDO` reader"]
pub type R = crate::R<Pa0IfamprfldoSpec>;
#[doc = "Register `PA0_IFAMPRFLDO` writer"]
pub type W = crate::W<Pa0IfamprfldoSpec>;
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
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pa0En {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pa0En> for bool {
    #[inline(always)]
    fn from(variant: Pa0En) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PA0_EN` reader - Internal. Only to be used through TI provided API."]
pub type Pa0EnR = crate::BitReader<Pa0En>;
impl Pa0EnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pa0En {
        match self.bits {
            true => Pa0En::En,
            false => Pa0En::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pa0En::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pa0En::Dis
    }
}
#[doc = "Field `PA0_EN` writer - Internal. Only to be used through TI provided API."]
pub type Pa0EnW<'a, REG> = crate::BitWriter<'a, REG, Pa0En>;
impl<'a, REG> Pa0EnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0En::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0En::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pa0Ramp {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Up = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Down = 0,
}
impl From<Pa0Ramp> for bool {
    #[inline(always)]
    fn from(variant: Pa0Ramp) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PA0_RAMP` reader - Internal. Only to be used through TI provided API."]
pub type Pa0RampR = crate::BitReader<Pa0Ramp>;
impl Pa0RampR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pa0Ramp {
        match self.bits {
            true => Pa0Ramp::Up,
            false => Pa0Ramp::Down,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_up(&self) -> bool {
        *self == Pa0Ramp::Up
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_down(&self) -> bool {
        *self == Pa0Ramp::Down
    }
}
#[doc = "Field `PA0_RAMP` writer - Internal. Only to be used through TI provided API."]
pub type Pa0RampW<'a, REG> = crate::BitWriter<'a, REG, Pa0Ramp>;
impl<'a, REG> Pa0RampW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn up(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Ramp::Up)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn down(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Ramp::Down)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pa0Spare2 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Pa0Spare2> for u8 {
    #[inline(always)]
    fn from(variant: Pa0Spare2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pa0Spare2 {
    type Ux = u8;
}
impl crate::IsEnum for Pa0Spare2 {}
#[doc = "Field `PA0_SPARE2` reader - Internal. Only to be used through TI provided API."]
pub type Pa0Spare2R = crate::FieldReader<Pa0Spare2>;
impl Pa0Spare2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pa0Spare2> {
        match self.bits {
            3 => Some(Pa0Spare2::Max),
            0 => Some(Pa0Spare2::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Pa0Spare2::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Pa0Spare2::Min
    }
}
#[doc = "Field `PA0_SPARE2` writer - Internal. Only to be used through TI provided API."]
pub type Pa0Spare2W<'a, REG> = crate::FieldWriter<'a, REG, 2, Pa0Spare2>;
impl<'a, REG> Pa0Spare2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Spare2::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Spare2::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pa0Rc {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Pa0Rc> for u8 {
    #[inline(always)]
    fn from(variant: Pa0Rc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pa0Rc {
    type Ux = u8;
}
impl crate::IsEnum for Pa0Rc {}
#[doc = "Field `PA0_RC` reader - Internal. Only to be used through TI provided API."]
pub type Pa0RcR = crate::FieldReader<Pa0Rc>;
impl Pa0RcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pa0Rc> {
        match self.bits {
            3 => Some(Pa0Rc::Max),
            0 => Some(Pa0Rc::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Pa0Rc::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Pa0Rc::Min
    }
}
#[doc = "Field `PA0_RC` writer - Internal. Only to be used through TI provided API."]
pub type Pa0RcW<'a, REG> = crate::FieldWriter<'a, REG, 2, Pa0Rc>;
impl<'a, REG> Pa0RcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Rc::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Rc::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pa0Vcadjfrst {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Max = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Pa0Vcadjfrst> for u8 {
    #[inline(always)]
    fn from(variant: Pa0Vcadjfrst) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pa0Vcadjfrst {
    type Ux = u8;
}
impl crate::IsEnum for Pa0Vcadjfrst {}
#[doc = "Field `PA0_VCADJFRST` reader - Internal. Only to be used through TI provided API."]
pub type Pa0VcadjfrstR = crate::FieldReader<Pa0Vcadjfrst>;
impl Pa0VcadjfrstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pa0Vcadjfrst> {
        match self.bits {
            7 => Some(Pa0Vcadjfrst::Max),
            0 => Some(Pa0Vcadjfrst::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Pa0Vcadjfrst::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Pa0Vcadjfrst::Min
    }
}
#[doc = "Field `PA0_VCADJFRST` writer - Internal. Only to be used through TI provided API."]
pub type Pa0VcadjfrstW<'a, REG> = crate::FieldWriter<'a, REG, 3, Pa0Vcadjfrst>;
impl<'a, REG> Pa0VcadjfrstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Vcadjfrst::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Vcadjfrst::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pa0Vcadjscnd {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Max = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Pa0Vcadjscnd> for u8 {
    #[inline(always)]
    fn from(variant: Pa0Vcadjscnd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pa0Vcadjscnd {
    type Ux = u8;
}
impl crate::IsEnum for Pa0Vcadjscnd {}
#[doc = "Field `PA0_VCADJSCND` reader - Internal. Only to be used through TI provided API."]
pub type Pa0VcadjscndR = crate::FieldReader<Pa0Vcadjscnd>;
impl Pa0VcadjscndR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pa0Vcadjscnd> {
        match self.bits {
            7 => Some(Pa0Vcadjscnd::Max),
            0 => Some(Pa0Vcadjscnd::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Pa0Vcadjscnd::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Pa0Vcadjscnd::Min
    }
}
#[doc = "Field `PA0_VCADJSCND` writer - Internal. Only to be used through TI provided API."]
pub type Pa0VcadjscndW<'a, REG> = crate::FieldWriter<'a, REG, 3, Pa0Vcadjscnd>;
impl<'a, REG> Pa0VcadjscndW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Vcadjscnd::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Vcadjscnd::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pa0Pa20dbmesdctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pa0Pa20dbmesdctl> for bool {
    #[inline(always)]
    fn from(variant: Pa0Pa20dbmesdctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PA0_PA20DBMESDCTL` reader - Internal. Only to be used through TI provided API."]
pub type Pa0Pa20dbmesdctlR = crate::BitReader<Pa0Pa20dbmesdctl>;
impl Pa0Pa20dbmesdctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pa0Pa20dbmesdctl {
        match self.bits {
            true => Pa0Pa20dbmesdctl::One,
            false => Pa0Pa20dbmesdctl::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pa0Pa20dbmesdctl::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pa0Pa20dbmesdctl::Zero
    }
}
#[doc = "Field `PA0_PA20DBMESDCTL` writer - Internal. Only to be used through TI provided API."]
pub type Pa0Pa20dbmesdctlW<'a, REG> = crate::BitWriter<'a, REG, Pa0Pa20dbmesdctl>;
impl<'a, REG> Pa0Pa20dbmesdctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Pa20dbmesdctl::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Pa20dbmesdctl::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pa0Biassel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pa0Biassel> for bool {
    #[inline(always)]
    fn from(variant: Pa0Biassel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PA0_BIASSEL` reader - Internal. Only to be used through TI provided API."]
pub type Pa0BiasselR = crate::BitReader<Pa0Biassel>;
impl Pa0BiasselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pa0Biassel {
        match self.bits {
            true => Pa0Biassel::One,
            false => Pa0Biassel::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pa0Biassel::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pa0Biassel::Zero
    }
}
#[doc = "Field `PA0_BIASSEL` writer - Internal. Only to be used through TI provided API."]
pub type Pa0BiasselW<'a, REG> = crate::BitWriter<'a, REG, Pa0Biassel>;
impl<'a, REG> Pa0BiasselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Biassel::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Biassel::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pa0Spare14 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Pa0Spare14> for u8 {
    #[inline(always)]
    fn from(variant: Pa0Spare14) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pa0Spare14 {
    type Ux = u8;
}
impl crate::IsEnum for Pa0Spare14 {}
#[doc = "Field `PA0_SPARE14` reader - Internal. Only to be used through TI provided API."]
pub type Pa0Spare14R = crate::FieldReader<Pa0Spare14>;
impl Pa0Spare14R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pa0Spare14> {
        match self.bits {
            3 => Some(Pa0Spare14::Max),
            0 => Some(Pa0Spare14::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Pa0Spare14::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Pa0Spare14::Min
    }
}
#[doc = "Field `PA0_SPARE14` writer - Internal. Only to be used through TI provided API."]
pub type Pa0Spare14W<'a, REG> = crate::FieldWriter<'a, REG, 2, Pa0Spare14>;
impl<'a, REG> Pa0Spare14W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Spare14::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Pa0Spare14::Min)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamprfldo_ifamp(&self) -> IfamprfldoIfampR {
        IfamprfldoIfampR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamprfldo_ifampib(&self) -> IfamprfldoIfampibR {
        IfamprfldoIfampibR::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamprfldo_aafcap(&self) -> IfamprfldoAafcapR {
        IfamprfldoAafcapR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamprfldo_en(&self) -> IfamprfldoEnR {
        IfamprfldoEnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamprfldo_trim(&self) -> IfamprfldoTrimR {
        IfamprfldoTrimR::new(((self.bits >> 9) & 0x7f) as u8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa0_en(&self) -> Pa0EnR {
        Pa0EnR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa0_ramp(&self) -> Pa0RampR {
        Pa0RampR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa0_spare2(&self) -> Pa0Spare2R {
        Pa0Spare2R::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa0_rc(&self) -> Pa0RcR {
        Pa0RcR::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa0_vcadjfrst(&self) -> Pa0VcadjfrstR {
        Pa0VcadjfrstR::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bits 25:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa0_vcadjscnd(&self) -> Pa0VcadjscndR {
        Pa0VcadjscndR::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa0_pa20dbmesdctl(&self) -> Pa0Pa20dbmesdctlR {
        Pa0Pa20dbmesdctlR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa0_biassel(&self) -> Pa0BiasselR {
        Pa0BiasselR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa0_spare14(&self) -> Pa0Spare14R {
        Pa0Spare14R::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamprfldo_ifamp(&mut self) -> IfamprfldoIfampW<Pa0IfamprfldoSpec> {
        IfamprfldoIfampW::new(self, 0)
    }
    #[doc = "Bits 1:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamprfldo_ifampib(&mut self) -> IfamprfldoIfampibW<Pa0IfamprfldoSpec> {
        IfamprfldoIfampibW::new(self, 1)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamprfldo_aafcap(&mut self) -> IfamprfldoAafcapW<Pa0IfamprfldoSpec> {
        IfamprfldoAafcapW::new(self, 4)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamprfldo_en(&mut self) -> IfamprfldoEnW<Pa0IfamprfldoSpec> {
        IfamprfldoEnW::new(self, 8)
    }
    #[doc = "Bits 9:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamprfldo_trim(&mut self) -> IfamprfldoTrimW<Pa0IfamprfldoSpec> {
        IfamprfldoTrimW::new(self, 9)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa0_en(&mut self) -> Pa0EnW<Pa0IfamprfldoSpec> {
        Pa0EnW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa0_ramp(&mut self) -> Pa0RampW<Pa0IfamprfldoSpec> {
        Pa0RampW::new(self, 17)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa0_spare2(&mut self) -> Pa0Spare2W<Pa0IfamprfldoSpec> {
        Pa0Spare2W::new(self, 18)
    }
    #[doc = "Bits 20:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa0_rc(&mut self) -> Pa0RcW<Pa0IfamprfldoSpec> {
        Pa0RcW::new(self, 20)
    }
    #[doc = "Bits 22:24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa0_vcadjfrst(&mut self) -> Pa0VcadjfrstW<Pa0IfamprfldoSpec> {
        Pa0VcadjfrstW::new(self, 22)
    }
    #[doc = "Bits 25:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa0_vcadjscnd(&mut self) -> Pa0VcadjscndW<Pa0IfamprfldoSpec> {
        Pa0VcadjscndW::new(self, 25)
    }
    #[doc = "Bit 28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa0_pa20dbmesdctl(&mut self) -> Pa0Pa20dbmesdctlW<Pa0IfamprfldoSpec> {
        Pa0Pa20dbmesdctlW::new(self, 28)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa0_biassel(&mut self) -> Pa0BiasselW<Pa0IfamprfldoSpec> {
        Pa0BiasselW::new(self, 29)
    }
    #[doc = "Bits 30:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pa0_spare14(&mut self) -> Pa0Spare14W<Pa0IfamprfldoSpec> {
        Pa0Spare14W::new(self, 30)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pa0_ifamprfldo::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pa0_ifamprfldo::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pa0IfamprfldoSpec;
impl crate::RegisterSpec for Pa0IfamprfldoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pa0_ifamprfldo::R`](R) reader structure"]
impl crate::Readable for Pa0IfamprfldoSpec {}
#[doc = "`write(|w| ..)` method takes [`pa0_ifamprfldo::W`](W) writer structure"]
impl crate::Writable for Pa0IfamprfldoSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PA0_IFAMPRFLDO to value 0"]
impl crate::Resettable for Pa0IfamprfldoSpec {
    const RESET_VALUE: u32 = 0;
}
