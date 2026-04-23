#[doc = "Register `PRE1_PRE0` reader"]
pub type R = crate::R<Pre1Pre0Spec>;
#[doc = "Register `PRE1_PRE0` writer"]
pub type W = crate::W<Pre1Pre0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Plldiv0 {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Plldiv0> for u8 {
    #[inline(always)]
    fn from(variant: Plldiv0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Plldiv0 {
    type Ux = u8;
}
impl crate::IsEnum for Plldiv0 {}
#[doc = "Field `PLLDIV0` reader - Internal. Only to be used through TI provided API."]
pub type Plldiv0R = crate::FieldReader<Plldiv0>;
impl Plldiv0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Plldiv0> {
        match self.bits {
            63 => Some(Plldiv0::Allones),
            0 => Some(Plldiv0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Plldiv0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Plldiv0::Allzeros
    }
}
#[doc = "Field `PLLDIV0` writer - Internal. Only to be used through TI provided API."]
pub type Plldiv0W<'a, REG> = crate::FieldWriter<'a, REG, 6, Plldiv0>;
impl<'a, REG> Plldiv0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Plldiv0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Plldiv0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare6 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Allones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare6> for u8 {
    #[inline(always)]
    fn from(variant: Spare6) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare6 {
    type Ux = u8;
}
impl crate::IsEnum for Spare6 {}
#[doc = "Field `SPARE6` reader - Internal. Only to be used through TI provided API."]
pub type Spare6R = crate::FieldReader<Spare6>;
impl Spare6R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare6> {
        match self.bits {
            3 => Some(Spare6::Allones),
            0 => Some(Spare6::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare6::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare6::Allzeros
    }
}
#[doc = "Field `SPARE6` writer - Internal. Only to be used through TI provided API."]
pub type Spare6W<'a, REG> = crate::FieldWriter<'a, REG, 2, Spare6>;
impl<'a, REG> Spare6W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare6::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare6::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Plldiv1 {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Plldiv1> for u8 {
    #[inline(always)]
    fn from(variant: Plldiv1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Plldiv1 {
    type Ux = u8;
}
impl crate::IsEnum for Plldiv1 {}
#[doc = "Field `PLLDIV1` reader - Internal. Only to be used through TI provided API."]
pub type Plldiv1R = crate::FieldReader<Plldiv1>;
impl Plldiv1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Plldiv1> {
        match self.bits {
            63 => Some(Plldiv1::Allones),
            0 => Some(Plldiv1::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Plldiv1::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Plldiv1::Allzeros
    }
}
#[doc = "Field `PLLDIV1` writer - Internal. Only to be used through TI provided API."]
pub type Plldiv1W<'a, REG> = crate::FieldWriter<'a, REG, 6, Plldiv1>;
impl<'a, REG> Plldiv1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Plldiv1::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Plldiv1::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare14 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Allones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare14> for u8 {
    #[inline(always)]
    fn from(variant: Spare14) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare14 {
    type Ux = u8;
}
impl crate::IsEnum for Spare14 {}
#[doc = "Field `SPARE14` reader - Internal. Only to be used through TI provided API."]
pub type Spare14R = crate::FieldReader<Spare14>;
impl Spare14R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare14> {
        match self.bits {
            3 => Some(Spare14::Allones),
            0 => Some(Spare14::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare14::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare14::Allzeros
    }
}
#[doc = "Field `SPARE14` writer - Internal. Only to be used through TI provided API."]
pub type Spare14W<'a, REG> = crate::FieldWriter<'a, REG, 2, Spare14>;
impl<'a, REG> Spare14W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare14::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare14::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hsddc {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Hsddc> for u8 {
    #[inline(always)]
    fn from(variant: Hsddc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hsddc {
    type Ux = u8;
}
impl crate::IsEnum for Hsddc {}
#[doc = "Field `HSDDC` reader - Internal. Only to be used through TI provided API."]
pub type HsddcR = crate::FieldReader<Hsddc>;
impl HsddcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Hsddc> {
        match self.bits {
            63 => Some(Hsddc::Allones),
            0 => Some(Hsddc::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Hsddc::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Hsddc::Allzeros
    }
}
#[doc = "Field `HSDDC` writer - Internal. Only to be used through TI provided API."]
pub type HsddcW<'a, REG> = crate::FieldWriter<'a, REG, 6, Hsddc>;
impl<'a, REG> HsddcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Hsddc::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Hsddc::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Calhsddc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Gate = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Nogate = 0,
}
impl From<Calhsddc> for bool {
    #[inline(always)]
    fn from(variant: Calhsddc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CALHSDDC` reader - Internal. Only to be used through TI provided API."]
pub type CalhsddcR = crate::BitReader<Calhsddc>;
impl CalhsddcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Calhsddc {
        match self.bits {
            true => Calhsddc::Gate,
            false => Calhsddc::Nogate,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gate(&self) -> bool {
        *self == Calhsddc::Gate
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nogate(&self) -> bool {
        *self == Calhsddc::Nogate
    }
}
#[doc = "Field `CALHSDDC` writer - Internal. Only to be used through TI provided API."]
pub type CalhsddcW<'a, REG> = crate::BitWriter<'a, REG, Calhsddc>;
impl<'a, REG> CalhsddcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gate(self) -> &'a mut crate::W<REG> {
        self.variant(Calhsddc::Gate)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nogate(self) -> &'a mut crate::W<REG> {
        self.variant(Calhsddc::Nogate)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Iirdiv {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Iirdiv> for u8 {
    #[inline(always)]
    fn from(variant: Iirdiv) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Iirdiv {
    type Ux = u8;
}
impl crate::IsEnum for Iirdiv {}
#[doc = "Field `IIRDIV` reader - Internal. Only to be used through TI provided API."]
pub type IirdivR = crate::FieldReader<Iirdiv>;
impl IirdivR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Iirdiv> {
        match self.bits {
            31 => Some(Iirdiv::Allones),
            0 => Some(Iirdiv::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Iirdiv::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Iirdiv::Allzeros
    }
}
#[doc = "Field `IIRDIV` writer - Internal. Only to be used through TI provided API."]
pub type IirdivW<'a, REG> = crate::FieldWriter<'a, REG, 5, Iirdiv>;
impl<'a, REG> IirdivW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Iirdiv::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Iirdiv::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iirord {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Second = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    First = 0,
}
impl From<Iirord> for bool {
    #[inline(always)]
    fn from(variant: Iirord) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IIRORD` reader - Internal. Only to be used through TI provided API."]
pub type IirordR = crate::BitReader<Iirord>;
impl IirordR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Iirord {
        match self.bits {
            true => Iirord::Second,
            false => Iirord::First,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_second(&self) -> bool {
        *self == Iirord::Second
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_first(&self) -> bool {
        *self == Iirord::First
    }
}
#[doc = "Field `IIRORD` writer - Internal. Only to be used through TI provided API."]
pub type IirordW<'a, REG> = crate::BitWriter<'a, REG, Iirord>;
impl<'a, REG> IirordW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn second(self) -> &'a mut crate::W<REG> {
        self.variant(Iirord::Second)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn first(self) -> &'a mut crate::W<REG> {
        self.variant(Iirord::First)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Iirbw {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    K16 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    K8 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    K4 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    K2 = 0,
}
impl From<Iirbw> for u8 {
    #[inline(always)]
    fn from(variant: Iirbw) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Iirbw {
    type Ux = u8;
}
impl crate::IsEnum for Iirbw {}
#[doc = "Field `IIRBW` reader - Internal. Only to be used through TI provided API."]
pub type IirbwR = crate::FieldReader<Iirbw>;
impl IirbwR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Iirbw {
        match self.bits {
            3 => Iirbw::K16,
            2 => Iirbw::K8,
            1 => Iirbw::K4,
            0 => Iirbw::K2,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_k16(&self) -> bool {
        *self == Iirbw::K16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_k8(&self) -> bool {
        *self == Iirbw::K8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_k4(&self) -> bool {
        *self == Iirbw::K4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_k2(&self) -> bool {
        *self == Iirbw::K2
    }
}
#[doc = "Field `IIRBW` writer - Internal. Only to be used through TI provided API."]
pub type IirbwW<'a, REG> = crate::FieldWriter<'a, REG, 2, Iirbw, crate::Safe>;
impl<'a, REG> IirbwW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn k16(self) -> &'a mut crate::W<REG> {
        self.variant(Iirbw::K16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn k8(self) -> &'a mut crate::W<REG> {
        self.variant(Iirbw::K8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn k4(self) -> &'a mut crate::W<REG> {
        self.variant(Iirbw::K4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn k2(self) -> &'a mut crate::W<REG> {
        self.variant(Iirbw::K2)
    }
}
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn plldiv0(&self) -> Plldiv0R {
        Plldiv0R::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare6(&self) -> Spare6R {
        Spare6R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn plldiv1(&self) -> Plldiv1R {
        Plldiv1R::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare14(&self) -> Spare14R {
        Spare14R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hsddc(&self) -> HsddcR {
        HsddcR::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn calhsddc(&self) -> CalhsddcR {
        CalhsddcR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 24:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirdiv(&self) -> IirdivR {
        IirdivR::new(((self.bits >> 24) & 0x1f) as u8)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirord(&self) -> IirordR {
        IirordR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirbw(&self) -> IirbwR {
        IirbwR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn plldiv0(&mut self) -> Plldiv0W<Pre1Pre0Spec> {
        Plldiv0W::new(self, 0)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare6(&mut self) -> Spare6W<Pre1Pre0Spec> {
        Spare6W::new(self, 6)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn plldiv1(&mut self) -> Plldiv1W<Pre1Pre0Spec> {
        Plldiv1W::new(self, 8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare14(&mut self) -> Spare14W<Pre1Pre0Spec> {
        Spare14W::new(self, 14)
    }
    #[doc = "Bits 16:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hsddc(&mut self) -> HsddcW<Pre1Pre0Spec> {
        HsddcW::new(self, 16)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn calhsddc(&mut self) -> CalhsddcW<Pre1Pre0Spec> {
        CalhsddcW::new(self, 22)
    }
    #[doc = "Bits 24:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iirdiv(&mut self) -> IirdivW<Pre1Pre0Spec> {
        IirdivW::new(self, 24)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iirord(&mut self) -> IirordW<Pre1Pre0Spec> {
        IirordW::new(self, 29)
    }
    #[doc = "Bits 30:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iirbw(&mut self) -> IirbwW<Pre1Pre0Spec> {
        IirbwW::new(self, 30)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pre1_pre0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pre1_pre0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pre1Pre0Spec;
impl crate::RegisterSpec for Pre1Pre0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pre1_pre0::R`](R) reader structure"]
impl crate::Readable for Pre1Pre0Spec {}
#[doc = "`write(|w| ..)` method takes [`pre1_pre0::W`](W) writer structure"]
impl crate::Writable for Pre1Pre0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PRE1_PRE0 to value 0"]
impl crate::Resettable for Pre1Pre0Spec {
    const RESET_VALUE: u32 = 0;
}
