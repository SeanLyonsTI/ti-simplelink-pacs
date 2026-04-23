#[doc = "Register `GPOCTL` reader"]
pub type R = crate::R<GpoctlSpec>;
#[doc = "Register `GPOCTL` writer"]
pub type W = crate::W<GpoctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo0> for bool {
    #[inline(always)]
    fn from(variant: Gpo0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO0` reader - Internal. Only to be used through TI provided API."]
pub type Gpo0R = crate::BitReader<Gpo0>;
impl Gpo0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo0 {
        match self.bits {
            true => Gpo0::One,
            false => Gpo0::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo0::Zero
    }
}
#[doc = "Field `GPO0` writer - Internal. Only to be used through TI provided API."]
pub type Gpo0W<'a, REG> = crate::BitWriter<'a, REG, Gpo0>;
impl<'a, REG> Gpo0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo1> for bool {
    #[inline(always)]
    fn from(variant: Gpo1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO1` reader - Internal. Only to be used through TI provided API."]
pub type Gpo1R = crate::BitReader<Gpo1>;
impl Gpo1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo1 {
        match self.bits {
            true => Gpo1::One,
            false => Gpo1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo1::Zero
    }
}
#[doc = "Field `GPO1` writer - Internal. Only to be used through TI provided API."]
pub type Gpo1W<'a, REG> = crate::BitWriter<'a, REG, Gpo1>;
impl<'a, REG> Gpo1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo2> for bool {
    #[inline(always)]
    fn from(variant: Gpo2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO2` reader - Internal. Only to be used through TI provided API."]
pub type Gpo2R = crate::BitReader<Gpo2>;
impl Gpo2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo2 {
        match self.bits {
            true => Gpo2::One,
            false => Gpo2::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo2::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo2::Zero
    }
}
#[doc = "Field `GPO2` writer - Internal. Only to be used through TI provided API."]
pub type Gpo2W<'a, REG> = crate::BitWriter<'a, REG, Gpo2>;
impl<'a, REG> Gpo2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo2::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo2::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo3> for bool {
    #[inline(always)]
    fn from(variant: Gpo3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO3` reader - Internal. Only to be used through TI provided API."]
pub type Gpo3R = crate::BitReader<Gpo3>;
impl Gpo3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo3 {
        match self.bits {
            true => Gpo3::One,
            false => Gpo3::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo3::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo3::Zero
    }
}
#[doc = "Field `GPO3` writer - Internal. Only to be used through TI provided API."]
pub type Gpo3W<'a, REG> = crate::BitWriter<'a, REG, Gpo3>;
impl<'a, REG> Gpo3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo3::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo3::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo4 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo4> for bool {
    #[inline(always)]
    fn from(variant: Gpo4) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO4` reader - Internal. Only to be used through TI provided API."]
pub type Gpo4R = crate::BitReader<Gpo4>;
impl Gpo4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo4 {
        match self.bits {
            true => Gpo4::One,
            false => Gpo4::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo4::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo4::Zero
    }
}
#[doc = "Field `GPO4` writer - Internal. Only to be used through TI provided API."]
pub type Gpo4W<'a, REG> = crate::BitWriter<'a, REG, Gpo4>;
impl<'a, REG> Gpo4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo4::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo4::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo5> for bool {
    #[inline(always)]
    fn from(variant: Gpo5) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO5` reader - Internal. Only to be used through TI provided API."]
pub type Gpo5R = crate::BitReader<Gpo5>;
impl Gpo5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo5 {
        match self.bits {
            true => Gpo5::One,
            false => Gpo5::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo5::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo5::Zero
    }
}
#[doc = "Field `GPO5` writer - Internal. Only to be used through TI provided API."]
pub type Gpo5W<'a, REG> = crate::BitWriter<'a, REG, Gpo5>;
impl<'a, REG> Gpo5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo5::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo5::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo6 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo6> for bool {
    #[inline(always)]
    fn from(variant: Gpo6) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO6` reader - Internal. Only to be used through TI provided API."]
pub type Gpo6R = crate::BitReader<Gpo6>;
impl Gpo6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo6 {
        match self.bits {
            true => Gpo6::One,
            false => Gpo6::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo6::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo6::Zero
    }
}
#[doc = "Field `GPO6` writer - Internal. Only to be used through TI provided API."]
pub type Gpo6W<'a, REG> = crate::BitWriter<'a, REG, Gpo6>;
impl<'a, REG> Gpo6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo6::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo6::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpo7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Gpo7> for bool {
    #[inline(always)]
    fn from(variant: Gpo7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPO7` reader - Internal. Only to be used through TI provided API."]
pub type Gpo7R = crate::BitReader<Gpo7>;
impl Gpo7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo7 {
        match self.bits {
            true => Gpo7::One,
            false => Gpo7::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Gpo7::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Gpo7::Zero
    }
}
#[doc = "Field `GPO7` writer - Internal. Only to be used through TI provided API."]
pub type Gpo7W<'a, REG> = crate::BitWriter<'a, REG, Gpo7>;
impl<'a, REG> Gpo7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo7::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo7::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw = 0,
}
impl From<Sel0> for bool {
    #[inline(always)]
    fn from(variant: Sel0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEL0` reader - Internal. Only to be used through TI provided API."]
pub type Sel0R = crate::BitReader<Sel0>;
impl Sel0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel0 {
        match self.bits {
            true => Sel0::Hw,
            false => Sel0::Sw,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hw(&self) -> bool {
        *self == Sel0::Hw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw(&self) -> bool {
        *self == Sel0::Sw
    }
}
#[doc = "Field `SEL0` writer - Internal. Only to be used through TI provided API."]
pub type Sel0W<'a, REG> = crate::BitWriter<'a, REG, Sel0>;
impl<'a, REG> Sel0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel0::Hw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel0::Sw)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw = 0,
}
impl From<Sel1> for bool {
    #[inline(always)]
    fn from(variant: Sel1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEL1` reader - Internal. Only to be used through TI provided API."]
pub type Sel1R = crate::BitReader<Sel1>;
impl Sel1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel1 {
        match self.bits {
            true => Sel1::Hw,
            false => Sel1::Sw,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hw(&self) -> bool {
        *self == Sel1::Hw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw(&self) -> bool {
        *self == Sel1::Sw
    }
}
#[doc = "Field `SEL1` writer - Internal. Only to be used through TI provided API."]
pub type Sel1W<'a, REG> = crate::BitWriter<'a, REG, Sel1>;
impl<'a, REG> Sel1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel1::Hw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel1::Sw)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw = 0,
}
impl From<Sel2> for bool {
    #[inline(always)]
    fn from(variant: Sel2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEL2` reader - Internal. Only to be used through TI provided API."]
pub type Sel2R = crate::BitReader<Sel2>;
impl Sel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel2 {
        match self.bits {
            true => Sel2::Hw,
            false => Sel2::Sw,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hw(&self) -> bool {
        *self == Sel2::Hw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw(&self) -> bool {
        *self == Sel2::Sw
    }
}
#[doc = "Field `SEL2` writer - Internal. Only to be used through TI provided API."]
pub type Sel2W<'a, REG> = crate::BitWriter<'a, REG, Sel2>;
impl<'a, REG> Sel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel2::Hw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel2::Sw)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw = 0,
}
impl From<Sel3> for bool {
    #[inline(always)]
    fn from(variant: Sel3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEL3` reader - Internal. Only to be used through TI provided API."]
pub type Sel3R = crate::BitReader<Sel3>;
impl Sel3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel3 {
        match self.bits {
            true => Sel3::Hw,
            false => Sel3::Sw,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hw(&self) -> bool {
        *self == Sel3::Hw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw(&self) -> bool {
        *self == Sel3::Sw
    }
}
#[doc = "Field `SEL3` writer - Internal. Only to be used through TI provided API."]
pub type Sel3W<'a, REG> = crate::BitWriter<'a, REG, Sel3>;
impl<'a, REG> Sel3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel3::Hw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel3::Sw)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel4 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw = 0,
}
impl From<Sel4> for bool {
    #[inline(always)]
    fn from(variant: Sel4) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEL4` reader - Internal. Only to be used through TI provided API."]
pub type Sel4R = crate::BitReader<Sel4>;
impl Sel4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel4 {
        match self.bits {
            true => Sel4::Hw,
            false => Sel4::Sw,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hw(&self) -> bool {
        *self == Sel4::Hw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw(&self) -> bool {
        *self == Sel4::Sw
    }
}
#[doc = "Field `SEL4` writer - Internal. Only to be used through TI provided API."]
pub type Sel4W<'a, REG> = crate::BitWriter<'a, REG, Sel4>;
impl<'a, REG> Sel4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel4::Hw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel4::Sw)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel5 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw = 0,
}
impl From<Sel5> for bool {
    #[inline(always)]
    fn from(variant: Sel5) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEL5` reader - Internal. Only to be used through TI provided API."]
pub type Sel5R = crate::BitReader<Sel5>;
impl Sel5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel5 {
        match self.bits {
            true => Sel5::Hw,
            false => Sel5::Sw,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hw(&self) -> bool {
        *self == Sel5::Hw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw(&self) -> bool {
        *self == Sel5::Sw
    }
}
#[doc = "Field `SEL5` writer - Internal. Only to be used through TI provided API."]
pub type Sel5W<'a, REG> = crate::BitWriter<'a, REG, Sel5>;
impl<'a, REG> Sel5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel5::Hw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel5::Sw)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel6 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw = 0,
}
impl From<Sel6> for bool {
    #[inline(always)]
    fn from(variant: Sel6) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEL6` reader - Internal. Only to be used through TI provided API."]
pub type Sel6R = crate::BitReader<Sel6>;
impl Sel6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel6 {
        match self.bits {
            true => Sel6::Hw,
            false => Sel6::Sw,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hw(&self) -> bool {
        *self == Sel6::Hw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw(&self) -> bool {
        *self == Sel6::Sw
    }
}
#[doc = "Field `SEL6` writer - Internal. Only to be used through TI provided API."]
pub type Sel6W<'a, REG> = crate::BitWriter<'a, REG, Sel6>;
impl<'a, REG> Sel6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel6::Hw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel6::Sw)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw = 0,
}
impl From<Sel7> for bool {
    #[inline(always)]
    fn from(variant: Sel7) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEL7` reader - Internal. Only to be used through TI provided API."]
pub type Sel7R = crate::BitReader<Sel7>;
impl Sel7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel7 {
        match self.bits {
            true => Sel7::Hw,
            false => Sel7::Sw,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hw(&self) -> bool {
        *self == Sel7::Hw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw(&self) -> bool {
        *self == Sel7::Sw
    }
}
#[doc = "Field `SEL7` writer - Internal. Only to be used through TI provided API."]
pub type Sel7W<'a, REG> = crate::BitWriter<'a, REG, Sel7>;
impl<'a, REG> Sel7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel7::Hw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw(self) -> &'a mut crate::W<REG> {
        self.variant(Sel7::Sw)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo0(&self) -> Gpo0R {
        Gpo0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo1(&self) -> Gpo1R {
        Gpo1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo2(&self) -> Gpo2R {
        Gpo2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo3(&self) -> Gpo3R {
        Gpo3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo4(&self) -> Gpo4R {
        Gpo4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo5(&self) -> Gpo5R {
        Gpo5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo6(&self) -> Gpo6R {
        Gpo6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo7(&self) -> Gpo7R {
        Gpo7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel0(&self) -> Sel0R {
        Sel0R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel1(&self) -> Sel1R {
        Sel1R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel2(&self) -> Sel2R {
        Sel2R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel3(&self) -> Sel3R {
        Sel3R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel4(&self) -> Sel4R {
        Sel4R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel5(&self) -> Sel5R {
        Sel5R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel6(&self) -> Sel6R {
        Sel6R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel7(&self) -> Sel7R {
        Sel7R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo0(&mut self) -> Gpo0W<GpoctlSpec> {
        Gpo0W::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo1(&mut self) -> Gpo1W<GpoctlSpec> {
        Gpo1W::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo2(&mut self) -> Gpo2W<GpoctlSpec> {
        Gpo2W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo3(&mut self) -> Gpo3W<GpoctlSpec> {
        Gpo3W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo4(&mut self) -> Gpo4W<GpoctlSpec> {
        Gpo4W::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo5(&mut self) -> Gpo5W<GpoctlSpec> {
        Gpo5W::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo6(&mut self) -> Gpo6W<GpoctlSpec> {
        Gpo6W::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo7(&mut self) -> Gpo7W<GpoctlSpec> {
        Gpo7W::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel0(&mut self) -> Sel0W<GpoctlSpec> {
        Sel0W::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel1(&mut self) -> Sel1W<GpoctlSpec> {
        Sel1W::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel2(&mut self) -> Sel2W<GpoctlSpec> {
        Sel2W::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel3(&mut self) -> Sel3W<GpoctlSpec> {
        Sel3W::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel4(&mut self) -> Sel4W<GpoctlSpec> {
        Sel4W::new(self, 12)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel5(&mut self) -> Sel5W<GpoctlSpec> {
        Sel5W::new(self, 13)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel6(&mut self) -> Sel6W<GpoctlSpec> {
        Sel6W::new(self, 14)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel7(&mut self) -> Sel7W<GpoctlSpec> {
        Sel7W::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpoctlSpec;
impl crate::RegisterSpec for GpoctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpoctl::R`](R) reader structure"]
impl crate::Readable for GpoctlSpec {}
#[doc = "`write(|w| ..)` method takes [`gpoctl::W`](W) writer structure"]
impl crate::Writable for GpoctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets GPOCTL to value 0"]
impl crate::Resettable for GpoctlSpec {
    const RESET_VALUE: u32 = 0;
}
