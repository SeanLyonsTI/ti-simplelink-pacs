#[doc = "Register `DEMDSXB0_DEMFEXB0` reader"]
pub type R = crate::R<Demdsxb0Demfexb0Spec>;
#[doc = "Register `DEMDSXB0_DEMFEXB0` writer"]
pub type W = crate::W<Demdsxb0Demfexb0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demfexb0B1srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bde1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cmix = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<Demfexb0B1srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Demfexb0B1srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demfexb0B1srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Demfexb0B1srcsel {}
#[doc = "Field `DEMFEXB0_B1SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demfexb0B1srcselR = crate::FieldReader<Demfexb0B1srcsel>;
impl Demfexb0B1srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demfexb0B1srcsel> {
        match self.bits {
            2 => Some(Demfexb0B1srcsel::Bde1),
            1 => Some(Demfexb0B1srcsel::Cmix),
            0 => Some(Demfexb0B1srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bde1(&self) -> bool {
        *self == Demfexb0B1srcsel::Bde1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cmix(&self) -> bool {
        *self == Demfexb0B1srcsel::Cmix
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Demfexb0B1srcsel::Input
    }
}
#[doc = "Field `DEMFEXB0_B1SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demfexb0B1srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demfexb0B1srcsel>;
impl<'a, REG> Demfexb0B1srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B1srcsel::Bde1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmix(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B1srcsel::Cmix)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B1srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demfexb0B2srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bde1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Codc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<Demfexb0B2srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Demfexb0B2srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demfexb0B2srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Demfexb0B2srcsel {}
#[doc = "Field `DEMFEXB0_B2SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demfexb0B2srcselR = crate::FieldReader<Demfexb0B2srcsel>;
impl Demfexb0B2srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demfexb0B2srcsel> {
        match self.bits {
            2 => Some(Demfexb0B2srcsel::Bde1),
            1 => Some(Demfexb0B2srcsel::Codc),
            0 => Some(Demfexb0B2srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bde1(&self) -> bool {
        *self == Demfexb0B2srcsel::Bde1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_codc(&self) -> bool {
        *self == Demfexb0B2srcsel::Codc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Demfexb0B2srcsel::Input
    }
}
#[doc = "Field `DEMFEXB0_B2SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demfexb0B2srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demfexb0B2srcsel>;
impl<'a, REG> Demfexb0B2srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B2srcsel::Bde1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn codc(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B2srcsel::Codc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B2srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demfexb0B3srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Cmix = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Codc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<Demfexb0B3srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Demfexb0B3srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demfexb0B3srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Demfexb0B3srcsel {}
#[doc = "Field `DEMFEXB0_B3SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demfexb0B3srcselR = crate::FieldReader<Demfexb0B3srcsel>;
impl Demfexb0B3srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demfexb0B3srcsel> {
        match self.bits {
            2 => Some(Demfexb0B3srcsel::Cmix),
            1 => Some(Demfexb0B3srcsel::Codc),
            0 => Some(Demfexb0B3srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cmix(&self) -> bool {
        *self == Demfexb0B3srcsel::Cmix
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_codc(&self) -> bool {
        *self == Demfexb0B3srcsel::Codc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Demfexb0B3srcsel::Input
    }
}
#[doc = "Field `DEMFEXB0_B3SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demfexb0B3srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demfexb0B3srcsel>;
impl<'a, REG> Demfexb0B3srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmix(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B3srcsel::Cmix)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn codc(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B3srcsel::Codc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B3srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demfexb0B4srcsel {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Demfexb0B4srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Demfexb0B4srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demfexb0B4srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Demfexb0B4srcsel {}
#[doc = "Field `DEMFEXB0_B4SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demfexb0B4srcselR = crate::FieldReader<Demfexb0B4srcsel>;
impl Demfexb0B4srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demfexb0B4srcsel> {
        match self.bits {
            3 => Some(Demfexb0B4srcsel::Ones),
            0 => Some(Demfexb0B4srcsel::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Demfexb0B4srcsel::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Demfexb0B4srcsel::Zeros
    }
}
#[doc = "Field `DEMFEXB0_B4SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demfexb0B4srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demfexb0B4srcsel>;
impl<'a, REG> Demfexb0B4srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B4srcsel::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0B4srcsel::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demfexb0Out1srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bde1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cmix = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Codc = 0,
}
impl From<Demfexb0Out1srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Demfexb0Out1srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demfexb0Out1srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Demfexb0Out1srcsel {}
#[doc = "Field `DEMFEXB0_OUT1SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demfexb0Out1srcselR = crate::FieldReader<Demfexb0Out1srcsel>;
impl Demfexb0Out1srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demfexb0Out1srcsel> {
        match self.bits {
            2 => Some(Demfexb0Out1srcsel::Bde1),
            1 => Some(Demfexb0Out1srcsel::Cmix),
            0 => Some(Demfexb0Out1srcsel::Codc),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bde1(&self) -> bool {
        *self == Demfexb0Out1srcsel::Bde1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cmix(&self) -> bool {
        *self == Demfexb0Out1srcsel::Cmix
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_codc(&self) -> bool {
        *self == Demfexb0Out1srcsel::Codc
    }
}
#[doc = "Field `DEMFEXB0_OUT1SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demfexb0Out1srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demfexb0Out1srcsel>;
impl<'a, REG> Demfexb0Out1srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0Out1srcsel::Bde1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmix(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0Out1srcsel::Cmix)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn codc(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0Out1srcsel::Codc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demfexb0Out1passthrough {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Demfexb0Out1passthrough> for bool {
    #[inline(always)]
    fn from(variant: Demfexb0Out1passthrough) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMFEXB0_OUT1PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Demfexb0Out1passthroughR = crate::BitReader<Demfexb0Out1passthrough>;
impl Demfexb0Out1passthroughR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demfexb0Out1passthrough {
        match self.bits {
            true => Demfexb0Out1passthrough::One,
            false => Demfexb0Out1passthrough::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Demfexb0Out1passthrough::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Demfexb0Out1passthrough::Zero
    }
}
#[doc = "Field `DEMFEXB0_OUT1PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Demfexb0Out1passthroughW<'a, REG> = crate::BitWriter<'a, REG, Demfexb0Out1passthrough>;
impl<'a, REG> Demfexb0Out1passthroughW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0Out1passthrough::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0Out1passthrough::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demfexb0Out2srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bde1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cmix = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Codc = 0,
}
impl From<Demfexb0Out2srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Demfexb0Out2srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demfexb0Out2srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Demfexb0Out2srcsel {}
#[doc = "Field `DEMFEXB0_OUT2SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demfexb0Out2srcselR = crate::FieldReader<Demfexb0Out2srcsel>;
impl Demfexb0Out2srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demfexb0Out2srcsel> {
        match self.bits {
            2 => Some(Demfexb0Out2srcsel::Bde1),
            1 => Some(Demfexb0Out2srcsel::Cmix),
            0 => Some(Demfexb0Out2srcsel::Codc),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bde1(&self) -> bool {
        *self == Demfexb0Out2srcsel::Bde1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cmix(&self) -> bool {
        *self == Demfexb0Out2srcsel::Cmix
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_codc(&self) -> bool {
        *self == Demfexb0Out2srcsel::Codc
    }
}
#[doc = "Field `DEMFEXB0_OUT2SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demfexb0Out2srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demfexb0Out2srcsel>;
impl<'a, REG> Demfexb0Out2srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0Out2srcsel::Bde1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmix(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0Out2srcsel::Cmix)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn codc(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0Out2srcsel::Codc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demfexb0Out2passthrough {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Demfexb0Out2passthrough> for bool {
    #[inline(always)]
    fn from(variant: Demfexb0Out2passthrough) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMFEXB0_OUT2PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Demfexb0Out2passthroughR = crate::BitReader<Demfexb0Out2passthrough>;
impl Demfexb0Out2passthroughR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demfexb0Out2passthrough {
        match self.bits {
            true => Demfexb0Out2passthrough::One,
            false => Demfexb0Out2passthrough::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Demfexb0Out2passthrough::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Demfexb0Out2passthrough::Zero
    }
}
#[doc = "Field `DEMFEXB0_OUT2PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Demfexb0Out2passthroughW<'a, REG> = crate::BitWriter<'a, REG, Demfexb0Out2passthrough>;
impl<'a, REG> Demfexb0Out2passthroughW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0Out2passthrough::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Demfexb0Out2passthrough::Zero)
    }
}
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
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfexb0_b1srcsel(&self) -> Demfexb0B1srcselR {
        Demfexb0B1srcselR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfexb0_b2srcsel(&self) -> Demfexb0B2srcselR {
        Demfexb0B2srcselR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfexb0_b3srcsel(&self) -> Demfexb0B3srcselR {
        Demfexb0B3srcselR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfexb0_b4srcsel(&self) -> Demfexb0B4srcselR {
        Demfexb0B4srcselR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfexb0_out1srcsel(&self) -> Demfexb0Out1srcselR {
        Demfexb0Out1srcselR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfexb0_out1passthrough(&self) -> Demfexb0Out1passthroughR {
        Demfexb0Out1passthroughR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfexb0_out2srcsel(&self) -> Demfexb0Out2srcselR {
        Demfexb0Out2srcselR::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfexb0_out2passthrough(&self) -> Demfexb0Out2passthroughR {
        Demfexb0Out2passthroughR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_b1srcsel(&self) -> Demdsxb0B1srcselR {
        Demdsxb0B1srcselR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_b2srcsel(&self) -> Demdsxb0B2srcselR {
        Demdsxb0B2srcselR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_outsrcsel1(&self) -> Demdsxb0Outsrcsel1R {
        Demdsxb0Outsrcsel1R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_outsrcsel2(&self) -> Demdsxb0Outsrcsel2R {
        Demdsxb0Outsrcsel2R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_out1passthrough(&self) -> Demdsxb0Out1passthroughR {
        Demdsxb0Out1passthroughR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demdsxb0_out2passthrough(&self) -> Demdsxb0Out2passthroughR {
        Demdsxb0Out2passthroughR::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfexb0_b1srcsel(&mut self) -> Demfexb0B1srcselW<Demdsxb0Demfexb0Spec> {
        Demfexb0B1srcselW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfexb0_b2srcsel(&mut self) -> Demfexb0B2srcselW<Demdsxb0Demfexb0Spec> {
        Demfexb0B2srcselW::new(self, 2)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfexb0_b3srcsel(&mut self) -> Demfexb0B3srcselW<Demdsxb0Demfexb0Spec> {
        Demfexb0B3srcselW::new(self, 4)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfexb0_b4srcsel(&mut self) -> Demfexb0B4srcselW<Demdsxb0Demfexb0Spec> {
        Demfexb0B4srcselW::new(self, 6)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfexb0_out1srcsel(&mut self) -> Demfexb0Out1srcselW<Demdsxb0Demfexb0Spec> {
        Demfexb0Out1srcselW::new(self, 8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfexb0_out1passthrough(&mut self) -> Demfexb0Out1passthroughW<Demdsxb0Demfexb0Spec> {
        Demfexb0Out1passthroughW::new(self, 10)
    }
    #[doc = "Bits 11:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfexb0_out2srcsel(&mut self) -> Demfexb0Out2srcselW<Demdsxb0Demfexb0Spec> {
        Demfexb0Out2srcselW::new(self, 11)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfexb0_out2passthrough(&mut self) -> Demfexb0Out2passthroughW<Demdsxb0Demfexb0Spec> {
        Demfexb0Out2passthroughW::new(self, 13)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_b1srcsel(&mut self) -> Demdsxb0B1srcselW<Demdsxb0Demfexb0Spec> {
        Demdsxb0B1srcselW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_b2srcsel(&mut self) -> Demdsxb0B2srcselW<Demdsxb0Demfexb0Spec> {
        Demdsxb0B2srcselW::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_outsrcsel1(&mut self) -> Demdsxb0Outsrcsel1W<Demdsxb0Demfexb0Spec> {
        Demdsxb0Outsrcsel1W::new(self, 18)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_outsrcsel2(&mut self) -> Demdsxb0Outsrcsel2W<Demdsxb0Demfexb0Spec> {
        Demdsxb0Outsrcsel2W::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_out1passthrough(&mut self) -> Demdsxb0Out1passthroughW<Demdsxb0Demfexb0Spec> {
        Demdsxb0Out1passthroughW::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demdsxb0_out2passthrough(&mut self) -> Demdsxb0Out2passthroughW<Demdsxb0Demfexb0Spec> {
        Demdsxb0Out2passthroughW::new(self, 21)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demdsxb0_demfexb0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demdsxb0_demfexb0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demdsxb0Demfexb0Spec;
impl crate::RegisterSpec for Demdsxb0Demfexb0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demdsxb0_demfexb0::R`](R) reader structure"]
impl crate::Readable for Demdsxb0Demfexb0Spec {}
#[doc = "`write(|w| ..)` method takes [`demdsxb0_demfexb0::W`](W) writer structure"]
impl crate::Writable for Demdsxb0Demfexb0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMDSXB0_DEMFEXB0 to value 0"]
impl crate::Resettable for Demdsxb0Demfexb0Spec {
    const RESET_VALUE: u32 = 0;
}
