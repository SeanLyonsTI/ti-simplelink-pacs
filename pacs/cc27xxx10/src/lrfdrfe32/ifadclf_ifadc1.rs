#[doc = "Register `IFADCLF_IFADC1` reader"]
pub type R = crate::R<IfadclfIfadc1Spec>;
#[doc = "Register `IFADCLF_IFADC1` writer"]
pub type W = crate::W<IfadclfIfadc1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invclkout {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Invclkout> for bool {
    #[inline(always)]
    fn from(variant: Invclkout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INVCLKOUT` reader - Internal. Only to be used through TI provided API."]
pub type InvclkoutR = crate::BitReader<Invclkout>;
impl InvclkoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Invclkout {
        match self.bits {
            true => Invclkout::En,
            false => Invclkout::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Invclkout::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Invclkout::Dis
    }
}
#[doc = "Field `INVCLKOUT` writer - Internal. Only to be used through TI provided API."]
pub type InvclkoutW<'a, REG> = crate::BitWriter<'a, REG, Invclkout>;
impl<'a, REG> InvclkoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Invclkout::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Invclkout::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lpftstmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Lpftstmode> for u8 {
    #[inline(always)]
    fn from(variant: Lpftstmode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Lpftstmode {
    type Ux = u8;
}
impl crate::IsEnum for Lpftstmode {}
#[doc = "Field `LPFTSTMODE` reader - Internal. Only to be used through TI provided API."]
pub type LpftstmodeR = crate::FieldReader<Lpftstmode>;
impl LpftstmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Lpftstmode> {
        match self.bits {
            1 => Some(Lpftstmode::En),
            0 => Some(Lpftstmode::Dis),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lpftstmode::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lpftstmode::Dis
    }
}
#[doc = "Field `LPFTSTMODE` writer - Internal. Only to be used through TI provided API."]
pub type LpftstmodeW<'a, REG> = crate::FieldWriter<'a, REG, 3, Lpftstmode>;
impl<'a, REG> LpftstmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lpftstmode::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lpftstmode::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adclfsrout {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Adclfsrout> for bool {
    #[inline(always)]
    fn from(variant: Adclfsrout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADCLFSROUT` reader - Internal. Only to be used through TI provided API."]
pub type AdclfsroutR = crate::BitReader<Adclfsrout>;
impl AdclfsroutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adclfsrout {
        match self.bits {
            true => Adclfsrout::En,
            false => Adclfsrout::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Adclfsrout::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Adclfsrout::Dis
    }
}
#[doc = "Field `ADCLFSROUT` writer - Internal. Only to be used through TI provided API."]
pub type AdclfsroutW<'a, REG> = crate::BitWriter<'a, REG, Adclfsrout>;
impl<'a, REG> AdclfsroutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Adclfsrout::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Adclfsrout::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adcdigclk {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Adcdigclk> for bool {
    #[inline(always)]
    fn from(variant: Adcdigclk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADCDIGCLK` reader - Internal. Only to be used through TI provided API."]
pub type AdcdigclkR = crate::BitReader<Adcdigclk>;
impl AdcdigclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adcdigclk {
        match self.bits {
            true => Adcdigclk::En,
            false => Adcdigclk::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Adcdigclk::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Adcdigclk::Dis
    }
}
#[doc = "Field `ADCDIGCLK` writer - Internal. Only to be used through TI provided API."]
pub type AdcdigclkW<'a, REG> = crate::BitWriter<'a, REG, Adcdigclk>;
impl<'a, REG> AdcdigclkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdigclk::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Adcdigclk::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clkgen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Clkgen> for bool {
    #[inline(always)]
    fn from(variant: Clkgen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CLKGEN` reader - Internal. Only to be used through TI provided API."]
pub type ClkgenR = crate::BitReader<Clkgen>;
impl ClkgenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clkgen {
        match self.bits {
            true => Clkgen::En,
            false => Clkgen::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Clkgen::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Clkgen::Dis
    }
}
#[doc = "Field `CLKGEN` writer - Internal. Only to be used through TI provided API."]
pub type ClkgenW<'a, REG> = crate::BitWriter<'a, REG, Clkgen>;
impl<'a, REG> ClkgenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Clkgen::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Clkgen::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rstn {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Dis = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    En = 0,
}
impl From<Rstn> for bool {
    #[inline(always)]
    fn from(variant: Rstn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RSTN` reader - Internal. Only to be used through TI provided API."]
pub type RstnR = crate::BitReader<Rstn>;
impl RstnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rstn {
        match self.bits {
            true => Rstn::Dis,
            false => Rstn::En,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rstn::Dis
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rstn::En
    }
}
#[doc = "Field `RSTN` writer - Internal. Only to be used through TI provided API."]
pub type RstnW<'a, REG> = crate::BitWriter<'a, REG, Rstn>;
impl<'a, REG> RstnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rstn::Dis)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rstn::En)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trim {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Ones = 63,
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
            63 => Some(Trim::Ones),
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
pub type TrimW<'a, REG> = crate::FieldWriter<'a, REG, 6, Trim>;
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
pub enum Nrz {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Nrz> for bool {
    #[inline(always)]
    fn from(variant: Nrz) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `NRZ` reader - Internal. Only to be used through TI provided API."]
pub type NrzR = crate::BitReader<Nrz>;
impl NrzR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Nrz {
        match self.bits {
            true => Nrz::En,
            false => Nrz::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Nrz::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Nrz::Dis
    }
}
#[doc = "Field `NRZ` writer - Internal. Only to be used through TI provided API."]
pub type NrzW<'a, REG> = crate::BitWriter<'a, REG, Nrz>;
impl<'a, REG> NrzW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Nrz::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Nrz::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Int3 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Int3> for u8 {
    #[inline(always)]
    fn from(variant: Int3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Int3 {
    type Ux = u8;
}
impl crate::IsEnum for Int3 {}
#[doc = "Field `INT3` reader - Internal. Only to be used through TI provided API."]
pub type Int3R = crate::FieldReader<Int3>;
impl Int3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Int3> {
        match self.bits {
            15 => Some(Int3::Ones),
            0 => Some(Int3::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Int3::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Int3::Zeros
    }
}
#[doc = "Field `INT3` writer - Internal. Only to be used through TI provided API."]
pub type Int3W<'a, REG> = crate::FieldWriter<'a, REG, 4, Int3>;
impl<'a, REG> Int3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Int3::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Int3::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ff1 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Ff1> for u8 {
    #[inline(always)]
    fn from(variant: Ff1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ff1 {
    type Ux = u8;
}
impl crate::IsEnum for Ff1 {}
#[doc = "Field `FF1` reader - Internal. Only to be used through TI provided API."]
pub type Ff1R = crate::FieldReader<Ff1>;
impl Ff1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ff1> {
        match self.bits {
            15 => Some(Ff1::Ones),
            0 => Some(Ff1::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Ff1::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Ff1::Zeros
    }
}
#[doc = "Field `FF1` writer - Internal. Only to be used through TI provided API."]
pub type Ff1W<'a, REG> = crate::FieldWriter<'a, REG, 4, Ff1>;
impl<'a, REG> Ff1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Ff1::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ff1::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ff2 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Ff2> for u8 {
    #[inline(always)]
    fn from(variant: Ff2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ff2 {
    type Ux = u8;
}
impl crate::IsEnum for Ff2 {}
#[doc = "Field `FF2` reader - Internal. Only to be used through TI provided API."]
pub type Ff2R = crate::FieldReader<Ff2>;
impl Ff2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ff2> {
        match self.bits {
            15 => Some(Ff2::Ones),
            0 => Some(Ff2::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Ff2::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Ff2::Zeros
    }
}
#[doc = "Field `FF2` writer - Internal. Only to be used through TI provided API."]
pub type Ff2W<'a, REG> = crate::FieldWriter<'a, REG, 4, Ff2>;
impl<'a, REG> Ff2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Ff2::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ff2::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ff3 {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Ff3> for u8 {
    #[inline(always)]
    fn from(variant: Ff3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ff3 {
    type Ux = u8;
}
impl crate::IsEnum for Ff3 {}
#[doc = "Field `FF3` reader - Internal. Only to be used through TI provided API."]
pub type Ff3R = crate::FieldReader<Ff3>;
impl Ff3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ff3> {
        match self.bits {
            15 => Some(Ff3::Ones),
            0 => Some(Ff3::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Ff3::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Ff3::Zeros
    }
}
#[doc = "Field `FF3` writer - Internal. Only to be used through TI provided API."]
pub type Ff3W<'a, REG> = crate::FieldWriter<'a, REG, 4, Ff3>;
impl<'a, REG> Ff3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Ff3::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ff3::Zeros)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn invclkout(&self) -> InvclkoutR {
        InvclkoutR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lpftstmode(&self) -> LpftstmodeR {
        LpftstmodeR::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adclfsrout(&self) -> AdclfsroutR {
        AdclfsroutR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcdigclk(&self) -> AdcdigclkR {
        AdcdigclkR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clkgen(&self) -> ClkgenR {
        ClkgenR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rstn(&self) -> RstnR {
        RstnR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 9:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trim(&self) -> TrimR {
        TrimR::new(((self.bits >> 9) & 0x3f) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nrz(&self) -> NrzR {
        NrzR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn int3(&self) -> Int3R {
        Int3R::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ff1(&self) -> Ff1R {
        Ff1R::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ff2(&self) -> Ff2R {
        Ff2R::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ff3(&self) -> Ff3R {
        Ff3R::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn invclkout(&mut self) -> InvclkoutW<IfadclfIfadc1Spec> {
        InvclkoutW::new(self, 0)
    }
    #[doc = "Bits 1:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lpftstmode(&mut self) -> LpftstmodeW<IfadclfIfadc1Spec> {
        LpftstmodeW::new(self, 1)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adclfsrout(&mut self) -> AdclfsroutW<IfadclfIfadc1Spec> {
        AdclfsroutW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn adcdigclk(&mut self) -> AdcdigclkW<IfadclfIfadc1Spec> {
        AdcdigclkW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clkgen(&mut self) -> ClkgenW<IfadclfIfadc1Spec> {
        ClkgenW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rstn(&mut self) -> RstnW<IfadclfIfadc1Spec> {
        RstnW::new(self, 7)
    }
    #[doc = "Bits 9:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trim(&mut self) -> TrimW<IfadclfIfadc1Spec> {
        TrimW::new(self, 9)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn nrz(&mut self) -> NrzW<IfadclfIfadc1Spec> {
        NrzW::new(self, 15)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn int3(&mut self) -> Int3W<IfadclfIfadc1Spec> {
        Int3W::new(self, 16)
    }
    #[doc = "Bits 20:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ff1(&mut self) -> Ff1W<IfadclfIfadc1Spec> {
        Ff1W::new(self, 20)
    }
    #[doc = "Bits 24:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ff2(&mut self) -> Ff2W<IfadclfIfadc1Spec> {
        Ff2W::new(self, 24)
    }
    #[doc = "Bits 28:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ff3(&mut self) -> Ff3W<IfadclfIfadc1Spec> {
        Ff3W::new(self, 28)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadclf_ifadc1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadclf_ifadc1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IfadclfIfadc1Spec;
impl crate::RegisterSpec for IfadclfIfadc1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifadclf_ifadc1::R`](R) reader structure"]
impl crate::Readable for IfadclfIfadc1Spec {}
#[doc = "`write(|w| ..)` method takes [`ifadclf_ifadc1::W`](W) writer structure"]
impl crate::Writable for IfadclfIfadc1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IFADCLF_IFADC1 to value 0"]
impl crate::Resettable for IfadclfIfadc1Spec {
    const RESET_VALUE: u32 = 0;
}
