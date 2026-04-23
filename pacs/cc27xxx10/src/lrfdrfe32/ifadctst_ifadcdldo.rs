#[doc = "Register `IFADCTST_IFADCDLDO` reader"]
pub type R = crate::R<IfadctstIfadcdldoSpec>;
#[doc = "Register `IFADCTST_IFADCDLDO` writer"]
pub type W = crate::W<IfadctstIfadcdldoSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ctl> for bool {
    #[inline(always)]
    fn from(variant: Ctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CTL` reader - Internal. Only to be used through TI provided API."]
pub type CtlR = crate::BitReader<Ctl>;
impl CtlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ctl {
        match self.bits {
            true => Ctl::En,
            false => Ctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ctl::Dis
    }
}
#[doc = "Field `CTL` writer - Internal. Only to be used through TI provided API."]
pub type CtlW<'a, REG> = crate::BitWriter<'a, REG, Ctl>;
impl<'a, REG> CtlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clamp {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Clamp> for bool {
    #[inline(always)]
    fn from(variant: Clamp) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLAMP` reader - Internal. Only to be used through TI provided API."]
pub type ClampR = crate::BitReader<Clamp>;
impl ClampR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clamp {
        match self.bits {
            true => Clamp::En,
            false => Clamp::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Clamp::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Clamp::Dis
    }
}
#[doc = "Field `CLAMP` writer - Internal. Only to be used through TI provided API."]
pub type ClampW<'a, REG> = crate::BitWriter<'a, REG, Clamp>;
impl<'a, REG> ClampW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Clamp::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Clamp::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bypass {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bypass> for bool {
    #[inline(always)]
    fn from(variant: Bypass) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BYPASS` reader - Internal. Only to be used through TI provided API."]
pub type BypassR = crate::BitReader<Bypass>;
impl BypassR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bypass {
        match self.bits {
            true => Bypass::En,
            false => Bypass::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bypass::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bypass::Dis
    }
}
#[doc = "Field `BYPASS` writer - Internal. Only to be used through TI provided API."]
pub type BypassW<'a, REG> = crate::BitWriter<'a, REG, Bypass>;
impl<'a, REG> BypassW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bypass::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bypass::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Itest {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Itest> for bool {
    #[inline(always)]
    fn from(variant: Itest) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ITEST` reader - Internal. Only to be used through TI provided API."]
pub type ItestR = crate::BitReader<Itest>;
impl ItestR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Itest {
        match self.bits {
            true => Itest::En,
            false => Itest::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Itest::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Itest::Dis
    }
}
#[doc = "Field `ITEST` writer - Internal. Only to be used through TI provided API."]
pub type ItestW<'a, REG> = crate::BitWriter<'a, REG, Itest>;
impl<'a, REG> ItestW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Itest::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Itest::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atestout {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Atestout> for bool {
    #[inline(always)]
    fn from(variant: Atestout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATESTOUT` reader - Internal. Only to be used through TI provided API."]
pub type AtestoutR = crate::BitReader<Atestout>;
impl AtestoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Atestout {
        match self.bits {
            true => Atestout::En,
            false => Atestout::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Atestout::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Atestout::Dis
    }
}
#[doc = "Field `ATESTOUT` writer - Internal. Only to be used through TI provided API."]
pub type AtestoutW<'a, REG> = crate::BitWriter<'a, REG, Atestout>;
impl<'a, REG> AtestoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Atestout::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Atestout::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atestfb {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Atestfb> for bool {
    #[inline(always)]
    fn from(variant: Atestfb) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATESTFB` reader - Internal. Only to be used through TI provided API."]
pub type AtestfbR = crate::BitReader<Atestfb>;
impl AtestfbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Atestfb {
        match self.bits {
            true => Atestfb::En,
            false => Atestfb::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Atestfb::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Atestfb::Dis
    }
}
#[doc = "Field `ATESTFB` writer - Internal. Only to be used through TI provided API."]
pub type AtestfbW<'a, REG> = crate::BitWriter<'a, REG, Atestfb>;
impl<'a, REG> AtestfbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Atestfb::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Atestfb::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atesterramp {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Atesterramp> for bool {
    #[inline(always)]
    fn from(variant: Atesterramp) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATESTERRAMP` reader - Internal. Only to be used through TI provided API."]
pub type AtesterrampR = crate::BitReader<Atesterramp>;
impl AtesterrampR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Atesterramp {
        match self.bits {
            true => Atesterramp::En,
            false => Atesterramp::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Atesterramp::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Atesterramp::Dis
    }
}
#[doc = "Field `ATESTERRAMP` writer - Internal. Only to be used through TI provided API."]
pub type AtesterrampW<'a, REG> = crate::BitWriter<'a, REG, Atesterramp>;
impl<'a, REG> AtesterrampW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Atesterramp::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Atesterramp::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spare7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Spare7> for bool {
    #[inline(always)]
    fn from(variant: Spare7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPARE7` reader - Internal. Only to be used through TI provided API."]
pub type Spare7R = crate::BitReader<Spare7>;
impl Spare7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spare7 {
        match self.bits {
            true => Spare7::One,
            false => Spare7::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Spare7::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Spare7::Zero
    }
}
#[doc = "Field `SPARE7` writer - Internal. Only to be used through TI provided API."]
pub type Spare7W<'a, REG> = crate::BitWriter<'a, REG, Spare7>;
impl<'a, REG> Spare7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Spare7::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Spare7::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trimout {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Ones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Trimout> for u8 {
    #[inline(always)]
    fn from(variant: Trimout) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trimout {
    type Ux = u8;
}
impl crate::IsEnum for Trimout {}
#[doc = "Field `TRIMOUT` reader - Internal. Only to be used through TI provided API."]
pub type TrimoutR = crate::FieldReader<Trimout>;
impl TrimoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trimout> {
        match self.bits {
            63 => Some(Trimout::Ones),
            0 => Some(Trimout::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Trimout::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Trimout::Zeros
    }
}
#[doc = "Field `TRIMOUT` writer - Internal. Only to be used through TI provided API."]
pub type TrimoutW<'a, REG> = crate::FieldWriter<'a, REG, 6, Trimout>;
impl<'a, REG> TrimoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Trimout::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Trimout::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Extclkn1 = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    None = 0,
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel {
    type Ux = u8;
}
impl crate::IsEnum for Sel {}
#[doc = "Field `SEL` reader - Internal. Only to be used through TI provided API."]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            31 => Some(Sel::Extclkn1),
            0 => Some(Sel::None),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_extclkn1(&self) -> bool {
        *self == Sel::Extclkn1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Sel::None
    }
}
#[doc = "Field `SEL` writer - Internal. Only to be used through TI provided API."]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 5, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn extclkn1(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Extclkn1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::None)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qcaldbc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Comp1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Comp0 = 0,
}
impl From<Qcaldbc> for bool {
    #[inline(always)]
    fn from(variant: Qcaldbc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `QCALDBC` reader - Internal. Only to be used through TI provided API."]
pub type QcaldbcR = crate::BitReader<Qcaldbc>;
impl QcaldbcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Qcaldbc {
        match self.bits {
            true => Qcaldbc::Comp1,
            false => Qcaldbc::Comp0,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_comp1(&self) -> bool {
        *self == Qcaldbc::Comp1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_comp0(&self) -> bool {
        *self == Qcaldbc::Comp0
    }
}
#[doc = "Field `QCALDBC` writer - Internal. Only to be used through TI provided API."]
pub type QcaldbcW<'a, REG> = crate::BitWriter<'a, REG, Qcaldbc>;
impl<'a, REG> QcaldbcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn comp1(self) -> &'a mut crate::W<REG> {
        self.variant(Qcaldbc::Comp1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn comp0(self) -> &'a mut crate::W<REG> {
        self.variant(Qcaldbc::Comp0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qcaldbiq {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Comp1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Comp0 = 0,
}
impl From<Qcaldbiq> for bool {
    #[inline(always)]
    fn from(variant: Qcaldbiq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `QCALDBIQ` reader - Internal. Only to be used through TI provided API."]
pub type QcaldbiqR = crate::BitReader<Qcaldbiq>;
impl QcaldbiqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Qcaldbiq {
        match self.bits {
            true => Qcaldbiq::Comp1,
            false => Qcaldbiq::Comp0,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_comp1(&self) -> bool {
        *self == Qcaldbiq::Comp1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_comp0(&self) -> bool {
        *self == Qcaldbiq::Comp0
    }
}
#[doc = "Field `QCALDBIQ` writer - Internal. Only to be used through TI provided API."]
pub type QcaldbiqW<'a, REG> = crate::BitWriter<'a, REG, Qcaldbiq>;
impl<'a, REG> QcaldbiqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn comp1(self) -> &'a mut crate::W<REG> {
        self.variant(Qcaldbiq::Comp1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn comp0(self) -> &'a mut crate::W<REG> {
        self.variant(Qcaldbiq::Comp0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extcurr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Extcurr> for bool {
    #[inline(always)]
    fn from(variant: Extcurr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EXTCURR` reader - Internal. Only to be used through TI provided API."]
pub type ExtcurrR = crate::BitReader<Extcurr>;
impl ExtcurrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Extcurr {
        match self.bits {
            true => Extcurr::En,
            false => Extcurr::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Extcurr::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Extcurr::Dis
    }
}
#[doc = "Field `EXTCURR` writer - Internal. Only to be used through TI provided API."]
pub type ExtcurrW<'a, REG> = crate::BitWriter<'a, REG, Extcurr>;
impl<'a, REG> ExtcurrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Extcurr::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Extcurr::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ctl(&self) -> CtlR {
        CtlR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clamp(&self) -> ClampR {
        ClampR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bypass(&self) -> BypassR {
        BypassR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn itest(&self) -> ItestR {
        ItestR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atestout(&self) -> AtestoutR {
        AtestoutR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atestfb(&self) -> AtestfbR {
        AtestfbR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atesterramp(&self) -> AtesterrampR {
        AtesterrampR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare7(&self) -> Spare7R {
        Spare7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trimout(&self) -> TrimoutR {
        TrimoutR::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 16:20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn qcaldbc(&self) -> QcaldbcR {
        QcaldbcR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn qcaldbiq(&self) -> QcaldbiqR {
        QcaldbiqR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn extcurr(&self) -> ExtcurrR {
        ExtcurrR::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ctl(&mut self) -> CtlW<IfadctstIfadcdldoSpec> {
        CtlW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clamp(&mut self) -> ClampW<IfadctstIfadcdldoSpec> {
        ClampW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bypass(&mut self) -> BypassW<IfadctstIfadcdldoSpec> {
        BypassW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn itest(&mut self) -> ItestW<IfadctstIfadcdldoSpec> {
        ItestW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atestout(&mut self) -> AtestoutW<IfadctstIfadcdldoSpec> {
        AtestoutW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atestfb(&mut self) -> AtestfbW<IfadctstIfadcdldoSpec> {
        AtestfbW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atesterramp(&mut self) -> AtesterrampW<IfadctstIfadcdldoSpec> {
        AtesterrampW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare7(&mut self) -> Spare7W<IfadctstIfadcdldoSpec> {
        Spare7W::new(self, 7)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trimout(&mut self) -> TrimoutW<IfadctstIfadcdldoSpec> {
        TrimoutW::new(self, 8)
    }
    #[doc = "Bits 16:20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel(&mut self) -> SelW<IfadctstIfadcdldoSpec> {
        SelW::new(self, 16)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn qcaldbc(&mut self) -> QcaldbcW<IfadctstIfadcdldoSpec> {
        QcaldbcW::new(self, 21)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn qcaldbiq(&mut self) -> QcaldbiqW<IfadctstIfadcdldoSpec> {
        QcaldbiqW::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn extcurr(&mut self) -> ExtcurrW<IfadctstIfadcdldoSpec> {
        ExtcurrW::new(self, 23)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadctst_ifadcdldo::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadctst_ifadcdldo::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IfadctstIfadcdldoSpec;
impl crate::RegisterSpec for IfadctstIfadcdldoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifadctst_ifadcdldo::R`](R) reader structure"]
impl crate::Readable for IfadctstIfadcdldoSpec {}
#[doc = "`write(|w| ..)` method takes [`ifadctst_ifadcdldo::W`](W) writer structure"]
impl crate::Writable for IfadctstIfadcdldoSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IFADCTST_IFADCDLDO to value 0"]
impl crate::Resettable for IfadctstIfadcdldoSpec {
    const RESET_VALUE: u32 = 0;
}
