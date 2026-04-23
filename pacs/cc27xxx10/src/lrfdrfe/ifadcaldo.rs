#[doc = "Register `IFADCALDO` reader"]
pub type R = crate::R<IfadcaldoSpec>;
#[doc = "Register `IFADCALDO` writer"]
pub type W = crate::W<IfadcaldoSpec>;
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
pub enum Atestinputref {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Atestinputref> for bool {
    #[inline(always)]
    fn from(variant: Atestinputref) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATESTINPUTREF` reader - Internal. Only to be used through TI provided API."]
pub type AtestinputrefR = crate::BitReader<Atestinputref>;
impl AtestinputrefR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Atestinputref {
        match self.bits {
            true => Atestinputref::En,
            false => Atestinputref::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Atestinputref::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Atestinputref::Dis
    }
}
#[doc = "Field `ATESTINPUTREF` writer - Internal. Only to be used through TI provided API."]
pub type AtestinputrefW<'a, REG> = crate::BitWriter<'a, REG, Atestinputref>;
impl<'a, REG> AtestinputrefW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Atestinputref::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Atestinputref::Dis)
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
pub enum Dummy {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Disn = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Enn = 0,
}
impl From<Dummy> for bool {
    #[inline(always)]
    fn from(variant: Dummy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DUMMY` reader - Internal. Only to be used through TI provided API."]
pub type DummyR = crate::BitReader<Dummy>;
impl DummyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dummy {
        match self.bits {
            true => Dummy::Disn,
            false => Dummy::Enn,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_disn(&self) -> bool {
        *self == Dummy::Disn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_enn(&self) -> bool {
        *self == Dummy::Enn
    }
}
#[doc = "Field `DUMMY` writer - Internal. Only to be used through TI provided API."]
pub type DummyW<'a, REG> = crate::BitWriter<'a, REG, Dummy>;
impl<'a, REG> DummyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn disn(self) -> &'a mut crate::W<REG> {
        self.variant(Dummy::Disn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn enn(self) -> &'a mut crate::W<REG> {
        self.variant(Dummy::Enn)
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
pub enum Atestvssana {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Atestvssana> for bool {
    #[inline(always)]
    fn from(variant: Atestvssana) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATESTVSSANA` reader - Internal. Only to be used through TI provided API."]
pub type AtestvssanaR = crate::BitReader<Atestvssana>;
impl AtestvssanaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Atestvssana {
        match self.bits {
            true => Atestvssana::En,
            false => Atestvssana::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Atestvssana::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Atestvssana::Dis
    }
}
#[doc = "Field `ATESTVSSANA` writer - Internal. Only to be used through TI provided API."]
pub type AtestvssanaW<'a, REG> = crate::BitWriter<'a, REG, Atestvssana>;
impl<'a, REG> AtestvssanaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Atestvssana::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Atestvssana::Dis)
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
    pub fn atestinputref(&self) -> AtestinputrefR {
        AtestinputrefR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atesterramp(&self) -> AtesterrampR {
        AtesterrampR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dummy(&self) -> DummyR {
        DummyR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trimout(&self) -> TrimoutR {
        TrimoutR::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atestvssana(&self) -> AtestvssanaR {
        AtestvssanaR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ctl(&mut self) -> CtlW<IfadcaldoSpec> {
        CtlW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn clamp(&mut self) -> ClampW<IfadcaldoSpec> {
        ClampW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bypass(&mut self) -> BypassW<IfadcaldoSpec> {
        BypassW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn itest(&mut self) -> ItestW<IfadcaldoSpec> {
        ItestW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atestout(&mut self) -> AtestoutW<IfadcaldoSpec> {
        AtestoutW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atestinputref(&mut self) -> AtestinputrefW<IfadcaldoSpec> {
        AtestinputrefW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atesterramp(&mut self) -> AtesterrampW<IfadcaldoSpec> {
        AtesterrampW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dummy(&mut self) -> DummyW<IfadcaldoSpec> {
        DummyW::new(self, 7)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trimout(&mut self) -> TrimoutW<IfadcaldoSpec> {
        TrimoutW::new(self, 8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atestvssana(&mut self) -> AtestvssanaW<IfadcaldoSpec> {
        AtestvssanaW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifadcaldo::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifadcaldo::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IfadcaldoSpec;
impl crate::RegisterSpec for IfadcaldoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifadcaldo::R`](R) reader structure"]
impl crate::Readable for IfadcaldoSpec {}
#[doc = "`write(|w| ..)` method takes [`ifadcaldo::W`](W) writer structure"]
impl crate::Writable for IfadcaldoSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IFADCALDO to value 0"]
impl crate::Resettable for IfadcaldoSpec {
    const RESET_VALUE: u32 = 0;
}
