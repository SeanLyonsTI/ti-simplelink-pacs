#[doc = "Register `CAL1_CAL0` reader"]
pub type R = crate::R<Cal1Cal0Spec>;
#[doc = "Register `CAL1_CAL0` writer"]
pub type W = crate::W<Cal1Cal0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cal0TdcSpare {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Allones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cal0TdcSpare> for u8 {
    #[inline(always)]
    fn from(variant: Cal0TdcSpare) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cal0TdcSpare {
    type Ux = u8;
}
impl crate::IsEnum for Cal0TdcSpare {}
#[doc = "Field `CAL0_TDC_SPARE` reader - Internal. Only to be used through TI provided API."]
pub type Cal0TdcSpareR = crate::FieldReader<Cal0TdcSpare>;
impl Cal0TdcSpareR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cal0TdcSpare> {
        match self.bits {
            3 => Some(Cal0TdcSpare::Allones),
            0 => Some(Cal0TdcSpare::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cal0TdcSpare::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cal0TdcSpare::Allzeros
    }
}
#[doc = "Field `CAL0_TDC_SPARE` writer - Internal. Only to be used through TI provided API."]
pub type Cal0TdcSpareW<'a, REG> = crate::FieldWriter<'a, REG, 2, Cal0TdcSpare>;
impl<'a, REG> Cal0TdcSpareW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0TdcSpare::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0TdcSpare::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cal0Tdcavg {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Repeat8Times = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Repeat4Times = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Repeat2Times = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Repeat1Time = 0,
}
impl From<Cal0Tdcavg> for u8 {
    #[inline(always)]
    fn from(variant: Cal0Tdcavg) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cal0Tdcavg {
    type Ux = u8;
}
impl crate::IsEnum for Cal0Tdcavg {}
#[doc = "Field `CAL0_TDCAVG` reader - Internal. Only to be used through TI provided API."]
pub type Cal0TdcavgR = crate::FieldReader<Cal0Tdcavg>;
impl Cal0TdcavgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cal0Tdcavg {
        match self.bits {
            3 => Cal0Tdcavg::Repeat8Times,
            2 => Cal0Tdcavg::Repeat4Times,
            1 => Cal0Tdcavg::Repeat2Times,
            0 => Cal0Tdcavg::Repeat1Time,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_repeat_8_times(&self) -> bool {
        *self == Cal0Tdcavg::Repeat8Times
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_repeat_4_times(&self) -> bool {
        *self == Cal0Tdcavg::Repeat4Times
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_repeat_2_times(&self) -> bool {
        *self == Cal0Tdcavg::Repeat2Times
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_repeat_1_time(&self) -> bool {
        *self == Cal0Tdcavg::Repeat1Time
    }
}
#[doc = "Field `CAL0_TDCAVG` writer - Internal. Only to be used through TI provided API."]
pub type Cal0TdcavgW<'a, REG> = crate::FieldWriter<'a, REG, 2, Cal0Tdcavg, crate::Safe>;
impl<'a, REG> Cal0TdcavgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn repeat_8_times(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Tdcavg::Repeat8Times)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn repeat_4_times(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Tdcavg::Repeat4Times)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn repeat_2_times(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Tdcavg::Repeat2Times)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn repeat_1_time(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Tdcavg::Repeat1Time)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cal0Kdco {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Cal0Kdco> for bool {
    #[inline(always)]
    fn from(variant: Cal0Kdco) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CAL0_KDCO` reader - Internal. Only to be used through TI provided API."]
pub type Cal0KdcoR = crate::BitReader<Cal0Kdco>;
impl Cal0KdcoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cal0Kdco {
        match self.bits {
            true => Cal0Kdco::En,
            false => Cal0Kdco::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cal0Kdco::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cal0Kdco::Dis
    }
}
#[doc = "Field `CAL0_KDCO` writer - Internal. Only to be used through TI provided API."]
pub type Cal0KdcoW<'a, REG> = crate::BitWriter<'a, REG, Cal0Kdco>;
impl<'a, REG> Cal0KdcoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Kdco::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Kdco::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cal0Ktdc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Cal0Ktdc> for bool {
    #[inline(always)]
    fn from(variant: Cal0Ktdc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CAL0_KTDC` reader - Internal. Only to be used through TI provided API."]
pub type Cal0KtdcR = crate::BitReader<Cal0Ktdc>;
impl Cal0KtdcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cal0Ktdc {
        match self.bits {
            true => Cal0Ktdc::En,
            false => Cal0Ktdc::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cal0Ktdc::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cal0Ktdc::Dis
    }
}
#[doc = "Field `CAL0_KTDC` writer - Internal. Only to be used through TI provided API."]
pub type Cal0KtdcW<'a, REG> = crate::BitWriter<'a, REG, Cal0Ktdc>;
impl<'a, REG> Cal0KtdcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Ktdc::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Ktdc::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cal0Mid {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Cal0Mid> for bool {
    #[inline(always)]
    fn from(variant: Cal0Mid) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CAL0_MID` reader - Internal. Only to be used through TI provided API."]
pub type Cal0MidR = crate::BitReader<Cal0Mid>;
impl Cal0MidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cal0Mid {
        match self.bits {
            true => Cal0Mid::En,
            false => Cal0Mid::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cal0Mid::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cal0Mid::Dis
    }
}
#[doc = "Field `CAL0_MID` writer - Internal. Only to be used through TI provided API."]
pub type Cal0MidW<'a, REG> = crate::BitWriter<'a, REG, Cal0Mid>;
impl<'a, REG> Cal0MidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Mid::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Mid::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cal0Crs {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Cal0Crs> for bool {
    #[inline(always)]
    fn from(variant: Cal0Crs) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CAL0_CRS` reader - Internal. Only to be used through TI provided API."]
pub type Cal0CrsR = crate::BitReader<Cal0Crs>;
impl Cal0CrsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cal0Crs {
        match self.bits {
            true => Cal0Crs::En,
            false => Cal0Crs::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cal0Crs::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cal0Crs::Dis
    }
}
#[doc = "Field `CAL0_CRS` writer - Internal. Only to be used through TI provided API."]
pub type Cal0CrsW<'a, REG> = crate::BitWriter<'a, REG, Cal0Crs>;
impl<'a, REG> Cal0CrsW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Crs::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Crs::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cal0Fcstart {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Allones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cal0Fcstart> for u8 {
    #[inline(always)]
    fn from(variant: Cal0Fcstart) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cal0Fcstart {
    type Ux = u8;
}
impl crate::IsEnum for Cal0Fcstart {}
#[doc = "Field `CAL0_FCSTART` reader - Internal. Only to be used through TI provided API."]
pub type Cal0FcstartR = crate::FieldReader<Cal0Fcstart>;
impl Cal0FcstartR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cal0Fcstart> {
        match self.bits {
            127 => Some(Cal0Fcstart::Allones),
            0 => Some(Cal0Fcstart::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cal0Fcstart::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cal0Fcstart::Allzeros
    }
}
#[doc = "Field `CAL0_FCSTART` writer - Internal. Only to be used through TI provided API."]
pub type Cal0FcstartW<'a, REG> = crate::FieldWriter<'a, REG, 7, Cal0Fcstart>;
impl<'a, REG> Cal0FcstartW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Fcstart::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Fcstart::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cal0Spare15 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Cal0Spare15> for bool {
    #[inline(always)]
    fn from(variant: Cal0Spare15) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CAL0_SPARE15` reader - Internal. Only to be used through TI provided API."]
pub type Cal0Spare15R = crate::BitReader<Cal0Spare15>;
impl Cal0Spare15R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cal0Spare15 {
        match self.bits {
            true => Cal0Spare15::One,
            false => Cal0Spare15::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Cal0Spare15::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Cal0Spare15::Zero
    }
}
#[doc = "Field `CAL0_SPARE15` writer - Internal. Only to be used through TI provided API."]
pub type Cal0Spare15W<'a, REG> = crate::BitWriter<'a, REG, Cal0Spare15>;
impl<'a, REG> Cal0Spare15W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Spare15::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Cal0Spare15::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cal1Fcbot {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Allones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cal1Fcbot> for u8 {
    #[inline(always)]
    fn from(variant: Cal1Fcbot) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cal1Fcbot {
    type Ux = u8;
}
impl crate::IsEnum for Cal1Fcbot {}
#[doc = "Field `CAL1_FCBOT` reader - Internal. Only to be used through TI provided API."]
pub type Cal1FcbotR = crate::FieldReader<Cal1Fcbot>;
impl Cal1FcbotR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cal1Fcbot> {
        match self.bits {
            127 => Some(Cal1Fcbot::Allones),
            0 => Some(Cal1Fcbot::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cal1Fcbot::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cal1Fcbot::Allzeros
    }
}
#[doc = "Field `CAL1_FCBOT` writer - Internal. Only to be used through TI provided API."]
pub type Cal1FcbotW<'a, REG> = crate::FieldWriter<'a, REG, 7, Cal1Fcbot>;
impl<'a, REG> Cal1FcbotW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cal1Fcbot::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cal1Fcbot::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cal1Spare7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Cal1Spare7> for bool {
    #[inline(always)]
    fn from(variant: Cal1Spare7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CAL1_SPARE7` reader - Internal. Only to be used through TI provided API."]
pub type Cal1Spare7R = crate::BitReader<Cal1Spare7>;
impl Cal1Spare7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cal1Spare7 {
        match self.bits {
            true => Cal1Spare7::One,
            false => Cal1Spare7::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Cal1Spare7::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Cal1Spare7::Zero
    }
}
#[doc = "Field `CAL1_SPARE7` writer - Internal. Only to be used through TI provided API."]
pub type Cal1Spare7W<'a, REG> = crate::BitWriter<'a, REG, Cal1Spare7>;
impl<'a, REG> Cal1Spare7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Cal1Spare7::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Cal1Spare7::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cal1Fctop {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Allones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cal1Fctop> for u8 {
    #[inline(always)]
    fn from(variant: Cal1Fctop) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cal1Fctop {
    type Ux = u8;
}
impl crate::IsEnum for Cal1Fctop {}
#[doc = "Field `CAL1_FCTOP` reader - Internal. Only to be used through TI provided API."]
pub type Cal1FctopR = crate::FieldReader<Cal1Fctop>;
impl Cal1FctopR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cal1Fctop> {
        match self.bits {
            127 => Some(Cal1Fctop::Allones),
            0 => Some(Cal1Fctop::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cal1Fctop::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cal1Fctop::Allzeros
    }
}
#[doc = "Field `CAL1_FCTOP` writer - Internal. Only to be used through TI provided API."]
pub type Cal1FctopW<'a, REG> = crate::FieldWriter<'a, REG, 7, Cal1Fctop>;
impl<'a, REG> Cal1FctopW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cal1Fctop::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cal1Fctop::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cal1Spare15 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Cal1Spare15> for bool {
    #[inline(always)]
    fn from(variant: Cal1Spare15) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CAL1_SPARE15` reader - Internal. Only to be used through TI provided API."]
pub type Cal1Spare15R = crate::BitReader<Cal1Spare15>;
impl Cal1Spare15R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cal1Spare15 {
        match self.bits {
            true => Cal1Spare15::One,
            false => Cal1Spare15::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Cal1Spare15::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Cal1Spare15::Zero
    }
}
#[doc = "Field `CAL1_SPARE15` writer - Internal. Only to be used through TI provided API."]
pub type Cal1Spare15W<'a, REG> = crate::BitWriter<'a, REG, Cal1Spare15>;
impl<'a, REG> Cal1Spare15W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Cal1Spare15::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Cal1Spare15::Zero)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal0_tdc_spare(&self) -> Cal0TdcSpareR {
        Cal0TdcSpareR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal0_tdcavg(&self) -> Cal0TdcavgR {
        Cal0TdcavgR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal0_kdco(&self) -> Cal0KdcoR {
        Cal0KdcoR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal0_ktdc(&self) -> Cal0KtdcR {
        Cal0KtdcR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal0_mid(&self) -> Cal0MidR {
        Cal0MidR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal0_crs(&self) -> Cal0CrsR {
        Cal0CrsR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal0_fcstart(&self) -> Cal0FcstartR {
        Cal0FcstartR::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal0_spare15(&self) -> Cal0Spare15R {
        Cal0Spare15R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal1_fcbot(&self) -> Cal1FcbotR {
        Cal1FcbotR::new(((self.bits >> 16) & 0x7f) as u8)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal1_spare7(&self) -> Cal1Spare7R {
        Cal1Spare7R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal1_fctop(&self) -> Cal1FctopR {
        Cal1FctopR::new(((self.bits >> 24) & 0x7f) as u8)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cal1_spare15(&self) -> Cal1Spare15R {
        Cal1Spare15R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal0_tdc_spare(&mut self) -> Cal0TdcSpareW<Cal1Cal0Spec> {
        Cal0TdcSpareW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal0_tdcavg(&mut self) -> Cal0TdcavgW<Cal1Cal0Spec> {
        Cal0TdcavgW::new(self, 2)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal0_kdco(&mut self) -> Cal0KdcoW<Cal1Cal0Spec> {
        Cal0KdcoW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal0_ktdc(&mut self) -> Cal0KtdcW<Cal1Cal0Spec> {
        Cal0KtdcW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal0_mid(&mut self) -> Cal0MidW<Cal1Cal0Spec> {
        Cal0MidW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal0_crs(&mut self) -> Cal0CrsW<Cal1Cal0Spec> {
        Cal0CrsW::new(self, 7)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal0_fcstart(&mut self) -> Cal0FcstartW<Cal1Cal0Spec> {
        Cal0FcstartW::new(self, 8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal0_spare15(&mut self) -> Cal0Spare15W<Cal1Cal0Spec> {
        Cal0Spare15W::new(self, 15)
    }
    #[doc = "Bits 16:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal1_fcbot(&mut self) -> Cal1FcbotW<Cal1Cal0Spec> {
        Cal1FcbotW::new(self, 16)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal1_spare7(&mut self) -> Cal1Spare7W<Cal1Cal0Spec> {
        Cal1Spare7W::new(self, 23)
    }
    #[doc = "Bits 24:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal1_fctop(&mut self) -> Cal1FctopW<Cal1Cal0Spec> {
        Cal1FctopW::new(self, 24)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cal1_spare15(&mut self) -> Cal1Spare15W<Cal1Cal0Spec> {
        Cal1Spare15W::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal1_cal0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal1_cal0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cal1Cal0Spec;
impl crate::RegisterSpec for Cal1Cal0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cal1_cal0::R`](R) reader structure"]
impl crate::Readable for Cal1Cal0Spec {}
#[doc = "`write(|w| ..)` method takes [`cal1_cal0::W`](W) writer structure"]
impl crate::Writable for Cal1Cal0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CAL1_CAL0 to value 0"]
impl crate::Resettable for Cal1Cal0Spec {
    const RESET_VALUE: u32 = 0;
}
