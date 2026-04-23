#[doc = "Register `DEMD2XB0_DEMDSXB0` reader"]
pub type R = crate::R<Demd2xb0Demdsxb0Spec>;
#[doc = "Register `DEMD2XB0_DEMDSXB0` writer"]
pub type W = crate::W<Demd2xb0Demdsxb0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demdsxb0B1srcsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Mafi = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<Demdsxb0B1srcsel> for bool {
    #[inline(always)]
    fn from(variant: Demdsxb0B1srcsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMDSXB0_B1SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demdsxb0B1srcselR = crate::BitReader<Demdsxb0B1srcsel>;
impl Demdsxb0B1srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demdsxb0B1srcsel {
        match self.bits {
            true => Demdsxb0B1srcsel::Mafi,
            false => Demdsxb0B1srcsel::Input,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafi(&self) -> bool {
        *self == Demdsxb0B1srcsel::Mafi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Demdsxb0B1srcsel::Input
    }
}
#[doc = "Field `DEMDSXB0_B1SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demdsxb0B1srcselW<'a, REG> = crate::BitWriter<'a, REG, Demdsxb0B1srcsel>;
impl<'a, REG> Demdsxb0B1srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafi(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0B1srcsel::Mafi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0B1srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demdsxb0B2srcsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Fife = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<Demdsxb0B2srcsel> for bool {
    #[inline(always)]
    fn from(variant: Demdsxb0B2srcsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMDSXB0_B2SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demdsxb0B2srcselR = crate::BitReader<Demdsxb0B2srcsel>;
impl Demdsxb0B2srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demdsxb0B2srcsel {
        match self.bits {
            true => Demdsxb0B2srcsel::Fife,
            false => Demdsxb0B2srcsel::Input,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fife(&self) -> bool {
        *self == Demdsxb0B2srcsel::Fife
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Demdsxb0B2srcsel::Input
    }
}
#[doc = "Field `DEMDSXB0_B2SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demdsxb0B2srcselW<'a, REG> = crate::BitWriter<'a, REG, Demdsxb0B2srcsel>;
impl<'a, REG> Demdsxb0B2srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fife(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0B2srcsel::Fife)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0B2srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demdsxb0Outsrcsel1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Mafi = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Fife = 0,
}
impl From<Demdsxb0Outsrcsel1> for bool {
    #[inline(always)]
    fn from(variant: Demdsxb0Outsrcsel1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMDSXB0_OUTSRCSEL1` reader - Internal. Only to be used through TI provided API."]
pub type Demdsxb0Outsrcsel1R = crate::BitReader<Demdsxb0Outsrcsel1>;
impl Demdsxb0Outsrcsel1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demdsxb0Outsrcsel1 {
        match self.bits {
            true => Demdsxb0Outsrcsel1::Mafi,
            false => Demdsxb0Outsrcsel1::Fife,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafi(&self) -> bool {
        *self == Demdsxb0Outsrcsel1::Mafi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fife(&self) -> bool {
        *self == Demdsxb0Outsrcsel1::Fife
    }
}
#[doc = "Field `DEMDSXB0_OUTSRCSEL1` writer - Internal. Only to be used through TI provided API."]
pub type Demdsxb0Outsrcsel1W<'a, REG> = crate::BitWriter<'a, REG, Demdsxb0Outsrcsel1>;
impl<'a, REG> Demdsxb0Outsrcsel1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafi(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0Outsrcsel1::Mafi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fife(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0Outsrcsel1::Fife)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demdsxb0Outsrcsel2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Mafi = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Fife = 0,
}
impl From<Demdsxb0Outsrcsel2> for bool {
    #[inline(always)]
    fn from(variant: Demdsxb0Outsrcsel2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMDSXB0_OUTSRCSEL2` reader - Internal. Only to be used through TI provided API."]
pub type Demdsxb0Outsrcsel2R = crate::BitReader<Demdsxb0Outsrcsel2>;
impl Demdsxb0Outsrcsel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demdsxb0Outsrcsel2 {
        match self.bits {
            true => Demdsxb0Outsrcsel2::Mafi,
            false => Demdsxb0Outsrcsel2::Fife,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafi(&self) -> bool {
        *self == Demdsxb0Outsrcsel2::Mafi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fife(&self) -> bool {
        *self == Demdsxb0Outsrcsel2::Fife
    }
}
#[doc = "Field `DEMDSXB0_OUTSRCSEL2` writer - Internal. Only to be used through TI provided API."]
pub type Demdsxb0Outsrcsel2W<'a, REG> = crate::BitWriter<'a, REG, Demdsxb0Outsrcsel2>;
impl<'a, REG> Demdsxb0Outsrcsel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafi(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0Outsrcsel2::Mafi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fife(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0Outsrcsel2::Fife)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demdsxb0Out1passthrough {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Demdsxb0Out1passthrough> for bool {
    #[inline(always)]
    fn from(variant: Demdsxb0Out1passthrough) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMDSXB0_OUT1PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Demdsxb0Out1passthroughR = crate::BitReader<Demdsxb0Out1passthrough>;
impl Demdsxb0Out1passthroughR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demdsxb0Out1passthrough {
        match self.bits {
            true => Demdsxb0Out1passthrough::One,
            false => Demdsxb0Out1passthrough::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Demdsxb0Out1passthrough::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Demdsxb0Out1passthrough::Zero
    }
}
#[doc = "Field `DEMDSXB0_OUT1PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Demdsxb0Out1passthroughW<'a, REG> = crate::BitWriter<'a, REG, Demdsxb0Out1passthrough>;
impl<'a, REG> Demdsxb0Out1passthroughW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0Out1passthrough::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0Out1passthrough::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demdsxb0Out2passthrough {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Demdsxb0Out2passthrough> for bool {
    #[inline(always)]
    fn from(variant: Demdsxb0Out2passthrough) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMDSXB0_OUT2PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Demdsxb0Out2passthroughR = crate::BitReader<Demdsxb0Out2passthrough>;
impl Demdsxb0Out2passthroughR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demdsxb0Out2passthrough {
        match self.bits {
            true => Demdsxb0Out2passthrough::One,
            false => Demdsxb0Out2passthrough::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Demdsxb0Out2passthrough::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Demdsxb0Out2passthrough::Zero
    }
}
#[doc = "Field `DEMDSXB0_OUT2PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Demdsxb0Out2passthroughW<'a, REG> = crate::BitWriter<'a, REG, Demdsxb0Out2passthrough>;
impl<'a, REG> Demdsxb0Out2passthroughW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0Out2passthrough::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Demdsxb0Out2passthrough::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demd2xb0B1srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pdif2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Stim = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<Demd2xb0B1srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Demd2xb0B1srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demd2xb0B1srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Demd2xb0B1srcsel {}
#[doc = "Field `DEMD2XB0_B1SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demd2xb0B1srcselR = crate::FieldReader<Demd2xb0B1srcsel>;
impl Demd2xb0B1srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demd2xb0B1srcsel> {
        match self.bits {
            2 => Some(Demd2xb0B1srcsel::Pdif2),
            1 => Some(Demd2xb0B1srcsel::Stim),
            0 => Some(Demd2xb0B1srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pdif2(&self) -> bool {
        *self == Demd2xb0B1srcsel::Pdif2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_stim(&self) -> bool {
        *self == Demd2xb0B1srcsel::Stim
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Demd2xb0B1srcsel::Input
    }
}
#[doc = "Field `DEMD2XB0_B1SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demd2xb0B1srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demd2xb0B1srcsel>;
impl<'a, REG> Demd2xb0B1srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif2(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0B1srcsel::Pdif2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0B1srcsel::Stim)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0B1srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demd2xb0B2srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pdif2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Mafc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<Demd2xb0B2srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Demd2xb0B2srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demd2xb0B2srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Demd2xb0B2srcsel {}
#[doc = "Field `DEMD2XB0_B2SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demd2xb0B2srcselR = crate::FieldReader<Demd2xb0B2srcsel>;
impl Demd2xb0B2srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demd2xb0B2srcsel> {
        match self.bits {
            2 => Some(Demd2xb0B2srcsel::Pdif2),
            1 => Some(Demd2xb0B2srcsel::Mafc),
            0 => Some(Demd2xb0B2srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pdif2(&self) -> bool {
        *self == Demd2xb0B2srcsel::Pdif2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafc(&self) -> bool {
        *self == Demd2xb0B2srcsel::Mafc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Demd2xb0B2srcsel::Input
    }
}
#[doc = "Field `DEMD2XB0_B2SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demd2xb0B2srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demd2xb0B2srcsel>;
impl<'a, REG> Demd2xb0B2srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif2(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0B2srcsel::Pdif2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0B2srcsel::Mafc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0B2srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demd2xb0Outsrcsel1 {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pdif2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Stim = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mafc = 0,
}
impl From<Demd2xb0Outsrcsel1> for u8 {
    #[inline(always)]
    fn from(variant: Demd2xb0Outsrcsel1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demd2xb0Outsrcsel1 {
    type Ux = u8;
}
impl crate::IsEnum for Demd2xb0Outsrcsel1 {}
#[doc = "Field `DEMD2XB0_OUTSRCSEL1` reader - Internal. Only to be used through TI provided API."]
pub type Demd2xb0Outsrcsel1R = crate::FieldReader<Demd2xb0Outsrcsel1>;
impl Demd2xb0Outsrcsel1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demd2xb0Outsrcsel1> {
        match self.bits {
            2 => Some(Demd2xb0Outsrcsel1::Pdif2),
            1 => Some(Demd2xb0Outsrcsel1::Stim),
            0 => Some(Demd2xb0Outsrcsel1::Mafc),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pdif2(&self) -> bool {
        *self == Demd2xb0Outsrcsel1::Pdif2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_stim(&self) -> bool {
        *self == Demd2xb0Outsrcsel1::Stim
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafc(&self) -> bool {
        *self == Demd2xb0Outsrcsel1::Mafc
    }
}
#[doc = "Field `DEMD2XB0_OUTSRCSEL1` writer - Internal. Only to be used through TI provided API."]
pub type Demd2xb0Outsrcsel1W<'a, REG> = crate::FieldWriter<'a, REG, 2, Demd2xb0Outsrcsel1>;
impl<'a, REG> Demd2xb0Outsrcsel1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif2(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0Outsrcsel1::Pdif2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0Outsrcsel1::Stim)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0Outsrcsel1::Mafc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demd2xb0Outsrcsel2 {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pdif2 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Stim = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mafc = 0,
}
impl From<Demd2xb0Outsrcsel2> for u8 {
    #[inline(always)]
    fn from(variant: Demd2xb0Outsrcsel2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demd2xb0Outsrcsel2 {
    type Ux = u8;
}
impl crate::IsEnum for Demd2xb0Outsrcsel2 {}
#[doc = "Field `DEMD2XB0_OUTSRCSEL2` reader - Internal. Only to be used through TI provided API."]
pub type Demd2xb0Outsrcsel2R = crate::FieldReader<Demd2xb0Outsrcsel2>;
impl Demd2xb0Outsrcsel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demd2xb0Outsrcsel2> {
        match self.bits {
            2 => Some(Demd2xb0Outsrcsel2::Pdif2),
            1 => Some(Demd2xb0Outsrcsel2::Stim),
            0 => Some(Demd2xb0Outsrcsel2::Mafc),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pdif2(&self) -> bool {
        *self == Demd2xb0Outsrcsel2::Pdif2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_stim(&self) -> bool {
        *self == Demd2xb0Outsrcsel2::Stim
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafc(&self) -> bool {
        *self == Demd2xb0Outsrcsel2::Mafc
    }
}
#[doc = "Field `DEMD2XB0_OUTSRCSEL2` writer - Internal. Only to be used through TI provided API."]
pub type Demd2xb0Outsrcsel2W<'a, REG> = crate::FieldWriter<'a, REG, 2, Demd2xb0Outsrcsel2>;
impl<'a, REG> Demd2xb0Outsrcsel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdif2(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0Outsrcsel2::Pdif2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0Outsrcsel2::Stim)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0Outsrcsel2::Mafc)
    }
}
#[doc = "Field `DEMD2XB0_OUT1PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Demd2xb0Out1passthroughR = crate::BitReader;
#[doc = "Field `DEMD2XB0_OUT1PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Demd2xb0Out1passthroughW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DEMD2XB0_OUT2PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Demd2xb0Out2passthroughR = crate::BitReader;
#[doc = "Field `DEMD2XB0_OUT2PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Demd2xb0Out2passthroughW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demd2xb0B3srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Stim = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Mafc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<Demd2xb0B3srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Demd2xb0B3srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demd2xb0B3srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Demd2xb0B3srcsel {}
#[doc = "Field `DEMD2XB0_B3SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demd2xb0B3srcselR = crate::FieldReader<Demd2xb0B3srcsel>;
impl Demd2xb0B3srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demd2xb0B3srcsel> {
        match self.bits {
            2 => Some(Demd2xb0B3srcsel::Stim),
            1 => Some(Demd2xb0B3srcsel::Mafc),
            0 => Some(Demd2xb0B3srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_stim(&self) -> bool {
        *self == Demd2xb0B3srcsel::Stim
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mafc(&self) -> bool {
        *self == Demd2xb0B3srcsel::Mafc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Demd2xb0B3srcsel::Input
    }
}
#[doc = "Field `DEMD2XB0_B3SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demd2xb0B3srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demd2xb0B3srcsel>;
impl<'a, REG> Demd2xb0B3srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn stim(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0B3srcsel::Stim)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafc(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0B3srcsel::Mafc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Demd2xb0B3srcsel::Input)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_b1srcsel(&self) -> Demdsxb0B1srcselR {
        Demdsxb0B1srcselR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_b2srcsel(&self) -> Demdsxb0B2srcselR {
        Demdsxb0B2srcselR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_outsrcsel1(&self) -> Demdsxb0Outsrcsel1R {
        Demdsxb0Outsrcsel1R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_outsrcsel2(&self) -> Demdsxb0Outsrcsel2R {
        Demdsxb0Outsrcsel2R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_out1passthrough(&self) -> Demdsxb0Out1passthroughR {
        Demdsxb0Out1passthroughR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_out2passthrough(&self) -> Demdsxb0Out2passthroughR {
        Demdsxb0Out2passthroughR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demd2xb0_b1srcsel(&self) -> Demd2xb0B1srcselR {
        Demd2xb0B1srcselR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demd2xb0_b2srcsel(&self) -> Demd2xb0B2srcselR {
        Demd2xb0B2srcselR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demd2xb0_outsrcsel1(&self) -> Demd2xb0Outsrcsel1R {
        Demd2xb0Outsrcsel1R::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demd2xb0_outsrcsel2(&self) -> Demd2xb0Outsrcsel2R {
        Demd2xb0Outsrcsel2R::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demd2xb0_out1passthrough(&self) -> Demd2xb0Out1passthroughR {
        Demd2xb0Out1passthroughR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demd2xb0_out2passthrough(&self) -> Demd2xb0Out2passthroughR {
        Demd2xb0Out2passthroughR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demd2xb0_b3srcsel(&self) -> Demd2xb0B3srcselR {
        Demd2xb0B3srcselR::new(((self.bits >> 26) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_b1srcsel(&mut self) -> Demdsxb0B1srcselW<Demd2xb0Demdsxb0Spec> {
        Demdsxb0B1srcselW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_b2srcsel(&mut self) -> Demdsxb0B2srcselW<Demd2xb0Demdsxb0Spec> {
        Demdsxb0B2srcselW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_outsrcsel1(&mut self) -> Demdsxb0Outsrcsel1W<Demd2xb0Demdsxb0Spec> {
        Demdsxb0Outsrcsel1W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_outsrcsel2(&mut self) -> Demdsxb0Outsrcsel2W<Demd2xb0Demdsxb0Spec> {
        Demdsxb0Outsrcsel2W::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_out1passthrough(&mut self) -> Demdsxb0Out1passthroughW<Demd2xb0Demdsxb0Spec> {
        Demdsxb0Out1passthroughW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_out2passthrough(&mut self) -> Demdsxb0Out2passthroughW<Demd2xb0Demdsxb0Spec> {
        Demdsxb0Out2passthroughW::new(self, 5)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demd2xb0_b1srcsel(&mut self) -> Demd2xb0B1srcselW<Demd2xb0Demdsxb0Spec> {
        Demd2xb0B1srcselW::new(self, 16)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demd2xb0_b2srcsel(&mut self) -> Demd2xb0B2srcselW<Demd2xb0Demdsxb0Spec> {
        Demd2xb0B2srcselW::new(self, 18)
    }
    #[doc = "Bits 20:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demd2xb0_outsrcsel1(&mut self) -> Demd2xb0Outsrcsel1W<Demd2xb0Demdsxb0Spec> {
        Demd2xb0Outsrcsel1W::new(self, 20)
    }
    #[doc = "Bits 22:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demd2xb0_outsrcsel2(&mut self) -> Demd2xb0Outsrcsel2W<Demd2xb0Demdsxb0Spec> {
        Demd2xb0Outsrcsel2W::new(self, 22)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demd2xb0_out1passthrough(&mut self) -> Demd2xb0Out1passthroughW<Demd2xb0Demdsxb0Spec> {
        Demd2xb0Out1passthroughW::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demd2xb0_out2passthrough(&mut self) -> Demd2xb0Out2passthroughW<Demd2xb0Demdsxb0Spec> {
        Demd2xb0Out2passthroughW::new(self, 25)
    }
    #[doc = "Bits 26:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demd2xb0_b3srcsel(&mut self) -> Demd2xb0B3srcselW<Demd2xb0Demdsxb0Spec> {
        Demd2xb0B3srcselW::new(self, 26)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demd2xb0_demdsxb0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demd2xb0_demdsxb0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demd2xb0Demdsxb0Spec;
impl crate::RegisterSpec for Demd2xb0Demdsxb0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demd2xb0_demdsxb0::R`](R) reader structure"]
impl crate::Readable for Demd2xb0Demdsxb0Spec {}
#[doc = "`write(|w| ..)` method takes [`demd2xb0_demdsxb0::W`](W) writer structure"]
impl crate::Writable for Demd2xb0Demdsxb0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMD2XB0_DEMDSXB0 to value 0"]
impl crate::Resettable for Demd2xb0Demdsxb0Spec {
    const RESET_VALUE: u32 = 0;
}
