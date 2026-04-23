#[doc = "Register `GPOCTRL1_GPOCTRL0` reader"]
pub type R = crate::R<Gpoctrl1Gpoctrl0Spec>;
#[doc = "Register `GPOCTRL1_GPOCTRL0` writer"]
pub type W = crate::W<Gpoctrl1Gpoctrl0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gpo0 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Three = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Loopback = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hwclk0 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw0 = 0,
}
impl From<Gpo0> for u8 {
    #[inline(always)]
    fn from(variant: Gpo0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Gpo0 {
    type Ux = u8;
}
impl crate::IsEnum for Gpo0 {}
#[doc = "Field `GPO0` reader - Internal. Only to be used through TI provided API."]
pub type Gpo0R = crate::FieldReader<Gpo0>;
impl Gpo0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo0 {
        match self.bits {
            3 => Gpo0::Three,
            2 => Gpo0::Loopback,
            1 => Gpo0::Hwclk0,
            0 => Gpo0::Sw0,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_three(&self) -> bool {
        *self == Gpo0::Three
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_loopback(&self) -> bool {
        *self == Gpo0::Loopback
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hwclk0(&self) -> bool {
        *self == Gpo0::Hwclk0
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw0(&self) -> bool {
        *self == Gpo0::Sw0
    }
}
#[doc = "Field `GPO0` writer - Internal. Only to be used through TI provided API."]
pub type Gpo0W<'a, REG> = crate::FieldWriter<'a, REG, 2, Gpo0, crate::Safe>;
impl<'a, REG> Gpo0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn three(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo0::Three)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn loopback(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo0::Loopback)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hwclk0(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo0::Hwclk0)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw0(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo0::Sw0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gpo1 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Three = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Two = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hwclk1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw1 = 0,
}
impl From<Gpo1> for u8 {
    #[inline(always)]
    fn from(variant: Gpo1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Gpo1 {
    type Ux = u8;
}
impl crate::IsEnum for Gpo1 {}
#[doc = "Field `GPO1` reader - Internal. Only to be used through TI provided API."]
pub type Gpo1R = crate::FieldReader<Gpo1>;
impl Gpo1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo1 {
        match self.bits {
            3 => Gpo1::Three,
            2 => Gpo1::Two,
            1 => Gpo1::Hwclk1,
            0 => Gpo1::Sw1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_three(&self) -> bool {
        *self == Gpo1::Three
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == Gpo1::Two
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hwclk1(&self) -> bool {
        *self == Gpo1::Hwclk1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw1(&self) -> bool {
        *self == Gpo1::Sw1
    }
}
#[doc = "Field `GPO1` writer - Internal. Only to be used through TI provided API."]
pub type Gpo1W<'a, REG> = crate::FieldWriter<'a, REG, 2, Gpo1, crate::Safe>;
impl<'a, REG> Gpo1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn three(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo1::Three)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo1::Two)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hwclk1(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo1::Hwclk1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw1(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo1::Sw1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gpo2 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Three = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Two = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    CorrPeakA = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw2 = 0,
}
impl From<Gpo2> for u8 {
    #[inline(always)]
    fn from(variant: Gpo2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Gpo2 {
    type Ux = u8;
}
impl crate::IsEnum for Gpo2 {}
#[doc = "Field `GPO2` reader - Internal. Only to be used through TI provided API."]
pub type Gpo2R = crate::FieldReader<Gpo2>;
impl Gpo2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo2 {
        match self.bits {
            3 => Gpo2::Three,
            2 => Gpo2::Two,
            1 => Gpo2::CorrPeakA,
            0 => Gpo2::Sw2,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_three(&self) -> bool {
        *self == Gpo2::Three
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == Gpo2::Two
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_corr_peak_a(&self) -> bool {
        *self == Gpo2::CorrPeakA
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw2(&self) -> bool {
        *self == Gpo2::Sw2
    }
}
#[doc = "Field `GPO2` writer - Internal. Only to be used through TI provided API."]
pub type Gpo2W<'a, REG> = crate::FieldWriter<'a, REG, 2, Gpo2, crate::Safe>;
impl<'a, REG> Gpo2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn three(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo2::Three)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo2::Two)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn corr_peak_a(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo2::CorrPeakA)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw2(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo2::Sw2)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gpo3 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Three = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Two = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    CorrPeakB = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw3 = 0,
}
impl From<Gpo3> for u8 {
    #[inline(always)]
    fn from(variant: Gpo3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Gpo3 {
    type Ux = u8;
}
impl crate::IsEnum for Gpo3 {}
#[doc = "Field `GPO3` reader - Internal. Only to be used through TI provided API."]
pub type Gpo3R = crate::FieldReader<Gpo3>;
impl Gpo3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo3 {
        match self.bits {
            3 => Gpo3::Three,
            2 => Gpo3::Two,
            1 => Gpo3::CorrPeakB,
            0 => Gpo3::Sw3,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_three(&self) -> bool {
        *self == Gpo3::Three
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == Gpo3::Two
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_corr_peak_b(&self) -> bool {
        *self == Gpo3::CorrPeakB
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw3(&self) -> bool {
        *self == Gpo3::Sw3
    }
}
#[doc = "Field `GPO3` writer - Internal. Only to be used through TI provided API."]
pub type Gpo3W<'a, REG> = crate::FieldWriter<'a, REG, 2, Gpo3, crate::Safe>;
impl<'a, REG> Gpo3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn three(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo3::Three)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo3::Two)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn corr_peak_b(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo3::CorrPeakB)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw3(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo3::Sw3)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gpo4 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Three = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Two = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    CorrPeakC = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw4 = 0,
}
impl From<Gpo4> for u8 {
    #[inline(always)]
    fn from(variant: Gpo4) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Gpo4 {
    type Ux = u8;
}
impl crate::IsEnum for Gpo4 {}
#[doc = "Field `GPO4` reader - Internal. Only to be used through TI provided API."]
pub type Gpo4R = crate::FieldReader<Gpo4>;
impl Gpo4R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo4 {
        match self.bits {
            3 => Gpo4::Three,
            2 => Gpo4::Two,
            1 => Gpo4::CorrPeakC,
            0 => Gpo4::Sw4,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_three(&self) -> bool {
        *self == Gpo4::Three
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == Gpo4::Two
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_corr_peak_c(&self) -> bool {
        *self == Gpo4::CorrPeakC
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw4(&self) -> bool {
        *self == Gpo4::Sw4
    }
}
#[doc = "Field `GPO4` writer - Internal. Only to be used through TI provided API."]
pub type Gpo4W<'a, REG> = crate::FieldWriter<'a, REG, 2, Gpo4, crate::Safe>;
impl<'a, REG> Gpo4W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn three(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo4::Three)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo4::Two)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn corr_peak_c(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo4::CorrPeakC)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw4(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo4::Sw4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gpo5 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Three = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Two = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    DemOutWord = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw5 = 0,
}
impl From<Gpo5> for u8 {
    #[inline(always)]
    fn from(variant: Gpo5) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Gpo5 {
    type Ux = u8;
}
impl crate::IsEnum for Gpo5 {}
#[doc = "Field `GPO5` reader - Internal. Only to be used through TI provided API."]
pub type Gpo5R = crate::FieldReader<Gpo5>;
impl Gpo5R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo5 {
        match self.bits {
            3 => Gpo5::Three,
            2 => Gpo5::Two,
            1 => Gpo5::DemOutWord,
            0 => Gpo5::Sw5,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_three(&self) -> bool {
        *self == Gpo5::Three
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == Gpo5::Two
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dem_out_word(&self) -> bool {
        *self == Gpo5::DemOutWord
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw5(&self) -> bool {
        *self == Gpo5::Sw5
    }
}
#[doc = "Field `GPO5` writer - Internal. Only to be used through TI provided API."]
pub type Gpo5W<'a, REG> = crate::FieldWriter<'a, REG, 2, Gpo5, crate::Safe>;
impl<'a, REG> Gpo5W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn three(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo5::Three)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo5::Two)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dem_out_word(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo5::DemOutWord)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw5(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo5::Sw5)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gpo6 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Three = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Two = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    TransparentOut = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw6 = 0,
}
impl From<Gpo6> for u8 {
    #[inline(always)]
    fn from(variant: Gpo6) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Gpo6 {
    type Ux = u8;
}
impl crate::IsEnum for Gpo6 {}
#[doc = "Field `GPO6` reader - Internal. Only to be used through TI provided API."]
pub type Gpo6R = crate::FieldReader<Gpo6>;
impl Gpo6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo6 {
        match self.bits {
            3 => Gpo6::Three,
            2 => Gpo6::Two,
            1 => Gpo6::TransparentOut,
            0 => Gpo6::Sw6,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_three(&self) -> bool {
        *self == Gpo6::Three
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == Gpo6::Two
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_transparent_out(&self) -> bool {
        *self == Gpo6::TransparentOut
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw6(&self) -> bool {
        *self == Gpo6::Sw6
    }
}
#[doc = "Field `GPO6` writer - Internal. Only to be used through TI provided API."]
pub type Gpo6W<'a, REG> = crate::FieldWriter<'a, REG, 2, Gpo6, crate::Safe>;
impl<'a, REG> Gpo6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn three(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo6::Three)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo6::Two)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn transparent_out(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo6::TransparentOut)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw6(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo6::Sw6)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gpo7 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Three = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Two = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    TopsmWait = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Sw7 = 0,
}
impl From<Gpo7> for u8 {
    #[inline(always)]
    fn from(variant: Gpo7) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Gpo7 {
    type Ux = u8;
}
impl crate::IsEnum for Gpo7 {}
#[doc = "Field `GPO7` reader - Internal. Only to be used through TI provided API."]
pub type Gpo7R = crate::FieldReader<Gpo7>;
impl Gpo7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpo7 {
        match self.bits {
            3 => Gpo7::Three,
            2 => Gpo7::Two,
            1 => Gpo7::TopsmWait,
            0 => Gpo7::Sw7,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_three(&self) -> bool {
        *self == Gpo7::Three
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == Gpo7::Two
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_topsm_wait(&self) -> bool {
        *self == Gpo7::TopsmWait
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sw7(&self) -> bool {
        *self == Gpo7::Sw7
    }
}
#[doc = "Field `GPO7` writer - Internal. Only to be used through TI provided API."]
pub type Gpo7W<'a, REG> = crate::FieldWriter<'a, REG, 2, Gpo7, crate::Safe>;
impl<'a, REG> Gpo7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn three(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo7::Three)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn two(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo7::Two)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn topsm_wait(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo7::TopsmWait)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw7(self) -> &'a mut crate::W<REG> {
        self.variant(Gpo7::Sw7)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sw {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Sw> for u8 {
    #[inline(always)]
    fn from(variant: Sw) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sw {
    type Ux = u8;
}
impl crate::IsEnum for Sw {}
#[doc = "Field `SW` reader - Internal. Only to be used through TI provided API."]
pub type SwR = crate::FieldReader<Sw>;
impl SwR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sw> {
        match self.bits {
            1 => Some(Sw::One),
            0 => Some(Sw::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Sw::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Sw::Zero
    }
}
#[doc = "Field `SW` writer - Internal. Only to be used through TI provided API."]
pub type SwW<'a, REG> = crate::FieldWriter<'a, REG, 8, Sw>;
impl<'a, REG> SwW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Sw::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Sw::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hwclkmux0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Hwclkmux0> for u8 {
    #[inline(always)]
    fn from(variant: Hwclkmux0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hwclkmux0 {
    type Ux = u8;
}
impl crate::IsEnum for Hwclkmux0 {}
#[doc = "Field `HWCLKMUX0` reader - Internal. Only to be used through TI provided API."]
pub type Hwclkmux0R = crate::FieldReader<Hwclkmux0>;
impl Hwclkmux0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Hwclkmux0> {
        match self.bits {
            1 => Some(Hwclkmux0::One),
            0 => Some(Hwclkmux0::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Hwclkmux0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Hwclkmux0::Zero
    }
}
#[doc = "Field `HWCLKMUX0` writer - Internal. Only to be used through TI provided API."]
pub type Hwclkmux0W<'a, REG> = crate::FieldWriter<'a, REG, 3, Hwclkmux0>;
impl<'a, REG> Hwclkmux0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkmux0::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkmux0::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hwclkmux1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Hwclkmux1> for u8 {
    #[inline(always)]
    fn from(variant: Hwclkmux1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hwclkmux1 {
    type Ux = u8;
}
impl crate::IsEnum for Hwclkmux1 {}
#[doc = "Field `HWCLKMUX1` reader - Internal. Only to be used through TI provided API."]
pub type Hwclkmux1R = crate::FieldReader<Hwclkmux1>;
impl Hwclkmux1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Hwclkmux1> {
        match self.bits {
            1 => Some(Hwclkmux1::One),
            0 => Some(Hwclkmux1::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Hwclkmux1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Hwclkmux1::Zero
    }
}
#[doc = "Field `HWCLKMUX1` writer - Internal. Only to be used through TI provided API."]
pub type Hwclkmux1W<'a, REG> = crate::FieldWriter<'a, REG, 3, Hwclkmux1>;
impl<'a, REG> Hwclkmux1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkmux1::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkmux1::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hwclkstretch {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Hwclkstretch> for u8 {
    #[inline(always)]
    fn from(variant: Hwclkstretch) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hwclkstretch {
    type Ux = u8;
}
impl crate::IsEnum for Hwclkstretch {}
#[doc = "Field `HWCLKSTRETCH` reader - Internal. Only to be used through TI provided API."]
pub type HwclkstretchR = crate::FieldReader<Hwclkstretch>;
impl HwclkstretchR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Hwclkstretch> {
        match self.bits {
            1 => Some(Hwclkstretch::One),
            0 => Some(Hwclkstretch::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Hwclkstretch::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Hwclkstretch::Zero
    }
}
#[doc = "Field `HWCLKSTRETCH` writer - Internal. Only to be used through TI provided API."]
pub type HwclkstretchW<'a, REG> = crate::FieldWriter<'a, REG, 2, Hwclkstretch>;
impl<'a, REG> HwclkstretchW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkstretch::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Hwclkstretch::Zero)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo0(&self) -> Gpo0R {
        Gpo0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo1(&self) -> Gpo1R {
        Gpo1R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo2(&self) -> Gpo2R {
        Gpo2R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo3(&self) -> Gpo3R {
        Gpo3R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo4(&self) -> Gpo4R {
        Gpo4R::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo5(&self) -> Gpo5R {
        Gpo5R::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo6(&self) -> Gpo6R {
        Gpo6R::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpo7(&self) -> Gpo7R {
        Gpo7R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sw(&self) -> SwR {
        SwR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hwclkmux0(&self) -> Hwclkmux0R {
        Hwclkmux0R::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 27:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hwclkmux1(&self) -> Hwclkmux1R {
        Hwclkmux1R::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bits 30:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hwclkstretch(&self) -> HwclkstretchR {
        HwclkstretchR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo0(&mut self) -> Gpo0W<Gpoctrl1Gpoctrl0Spec> {
        Gpo0W::new(self, 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo1(&mut self) -> Gpo1W<Gpoctrl1Gpoctrl0Spec> {
        Gpo1W::new(self, 2)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo2(&mut self) -> Gpo2W<Gpoctrl1Gpoctrl0Spec> {
        Gpo2W::new(self, 4)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo3(&mut self) -> Gpo3W<Gpoctrl1Gpoctrl0Spec> {
        Gpo3W::new(self, 6)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo4(&mut self) -> Gpo4W<Gpoctrl1Gpoctrl0Spec> {
        Gpo4W::new(self, 8)
    }
    #[doc = "Bits 10:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo5(&mut self) -> Gpo5W<Gpoctrl1Gpoctrl0Spec> {
        Gpo5W::new(self, 10)
    }
    #[doc = "Bits 12:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo6(&mut self) -> Gpo6W<Gpoctrl1Gpoctrl0Spec> {
        Gpo6W::new(self, 12)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpo7(&mut self) -> Gpo7W<Gpoctrl1Gpoctrl0Spec> {
        Gpo7W::new(self, 14)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sw(&mut self) -> SwW<Gpoctrl1Gpoctrl0Spec> {
        SwW::new(self, 16)
    }
    #[doc = "Bits 24:26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hwclkmux0(&mut self) -> Hwclkmux0W<Gpoctrl1Gpoctrl0Spec> {
        Hwclkmux0W::new(self, 24)
    }
    #[doc = "Bits 27:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hwclkmux1(&mut self) -> Hwclkmux1W<Gpoctrl1Gpoctrl0Spec> {
        Hwclkmux1W::new(self, 27)
    }
    #[doc = "Bits 30:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hwclkstretch(&mut self) -> HwclkstretchW<Gpoctrl1Gpoctrl0Spec> {
        HwclkstretchW::new(self, 30)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gpoctrl1_gpoctrl0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gpoctrl1_gpoctrl0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gpoctrl1Gpoctrl0Spec;
impl crate::RegisterSpec for Gpoctrl1Gpoctrl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpoctrl1_gpoctrl0::R`](R) reader structure"]
impl crate::Readable for Gpoctrl1Gpoctrl0Spec {}
#[doc = "`write(|w| ..)` method takes [`gpoctrl1_gpoctrl0::W`](W) writer structure"]
impl crate::Writable for Gpoctrl1Gpoctrl0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets GPOCTRL1_GPOCTRL0 to value 0"]
impl crate::Resettable for Gpoctrl1Gpoctrl0Spec {
    const RESET_VALUE: u32 = 0;
}
