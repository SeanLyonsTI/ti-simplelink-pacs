#[doc = "Register `DEMFEXB0_DEMFIDC0` reader"]
pub type R = crate::R<Demfexb0Demfidc0Spec>;
#[doc = "Register `DEMFEXB0_DEMFIDC0` writer"]
pub type W = crate::W<Demfexb0Demfidc0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Accen> for bool {
    #[inline(always)]
    fn from(variant: Accen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACCEN` reader - Internal. Only to be used through TI provided API."]
pub type AccenR = crate::BitReader<Accen>;
impl AccenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accen {
        match self.bits {
            true => Accen::On,
            false => Accen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Accen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Accen::Off
    }
}
#[doc = "Field `ACCEN` writer - Internal. Only to be used through TI provided API."]
pub type AccenW<'a, REG> = crate::BitWriter<'a, REG, Accen>;
impl<'a, REG> AccenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Accen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Accen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cont = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Single = 0,
}
impl From<Accmode> for bool {
    #[inline(always)]
    fn from(variant: Accmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACCMODE` reader - Internal. Only to be used through TI provided API."]
pub type AccmodeR = crate::BitReader<Accmode>;
impl AccmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accmode {
        match self.bits {
            true => Accmode::Cont,
            false => Accmode::Single,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cont(&self) -> bool {
        *self == Accmode::Cont
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == Accmode::Single
    }
}
#[doc = "Field `ACCMODE` writer - Internal. Only to be used through TI provided API."]
pub type AccmodeW<'a, REG> = crate::BitWriter<'a, REG, Accmode>;
impl<'a, REG> AccmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cont(self) -> &'a mut crate::W<REG> {
        self.variant(Accmode::Cont)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn single(self) -> &'a mut crate::W<REG> {
        self.variant(Accmode::Single)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Accperiod {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Smpl512 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Smpl128 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Smpl32 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Smpl8 = 0,
}
impl From<Accperiod> for u8 {
    #[inline(always)]
    fn from(variant: Accperiod) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Accperiod {
    type Ux = u8;
}
impl crate::IsEnum for Accperiod {}
#[doc = "Field `ACCPERIOD` reader - Internal. Only to be used through TI provided API."]
pub type AccperiodR = crate::FieldReader<Accperiod>;
impl AccperiodR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accperiod {
        match self.bits {
            3 => Accperiod::Smpl512,
            2 => Accperiod::Smpl128,
            1 => Accperiod::Smpl32,
            0 => Accperiod::Smpl8,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl512(&self) -> bool {
        *self == Accperiod::Smpl512
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl128(&self) -> bool {
        *self == Accperiod::Smpl128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl32(&self) -> bool {
        *self == Accperiod::Smpl32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl8(&self) -> bool {
        *self == Accperiod::Smpl8
    }
}
#[doc = "Field `ACCPERIOD` writer - Internal. Only to be used through TI provided API."]
pub type AccperiodW<'a, REG> = crate::FieldWriter<'a, REG, 2, Accperiod, crate::Safe>;
impl<'a, REG> AccperiodW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl512(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl512)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl128(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl32(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl8(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Compsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Acc = 2,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Manual = 0,
}
impl From<Compsel> for u8 {
    #[inline(always)]
    fn from(variant: Compsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Compsel {
    type Ux = u8;
}
impl crate::IsEnum for Compsel {}
#[doc = "Field `COMPSEL` reader - Internal. Only to be used through TI provided API."]
pub type CompselR = crate::FieldReader<Compsel>;
impl CompselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Compsel> {
        match self.bits {
            2 => Some(Compsel::Acc),
            0 => Some(Compsel::Manual),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_acc(&self) -> bool {
        *self == Compsel::Acc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_manual(&self) -> bool {
        *self == Compsel::Manual
    }
}
#[doc = "Field `COMPSEL` writer - Internal. Only to be used through TI provided API."]
pub type CompselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Compsel>;
impl<'a, REG> CompselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc(self) -> &'a mut crate::W<REG> {
        self.variant(Compsel::Acc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn manual(self) -> &'a mut crate::W<REG> {
        self.variant(Compsel::Manual)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B1srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bde1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cmix = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<B1srcsel> for u8 {
    #[inline(always)]
    fn from(variant: B1srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B1srcsel {
    type Ux = u8;
}
impl crate::IsEnum for B1srcsel {}
#[doc = "Field `B1SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type B1srcselR = crate::FieldReader<B1srcsel>;
impl B1srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<B1srcsel> {
        match self.bits {
            2 => Some(B1srcsel::Bde1),
            1 => Some(B1srcsel::Cmix),
            0 => Some(B1srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bde1(&self) -> bool {
        *self == B1srcsel::Bde1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cmix(&self) -> bool {
        *self == B1srcsel::Cmix
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B1srcsel::Input
    }
}
#[doc = "Field `B1SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type B1srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, B1srcsel>;
impl<'a, REG> B1srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsel::Bde1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmix(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsel::Cmix)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B2srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bde1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Codc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<B2srcsel> for u8 {
    #[inline(always)]
    fn from(variant: B2srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B2srcsel {
    type Ux = u8;
}
impl crate::IsEnum for B2srcsel {}
#[doc = "Field `B2SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type B2srcselR = crate::FieldReader<B2srcsel>;
impl B2srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<B2srcsel> {
        match self.bits {
            2 => Some(B2srcsel::Bde1),
            1 => Some(B2srcsel::Codc),
            0 => Some(B2srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bde1(&self) -> bool {
        *self == B2srcsel::Bde1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_codc(&self) -> bool {
        *self == B2srcsel::Codc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B2srcsel::Input
    }
}
#[doc = "Field `B2SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type B2srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, B2srcsel>;
impl<'a, REG> B2srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsel::Bde1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn codc(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsel::Codc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B3srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Cmix = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Codc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<B3srcsel> for u8 {
    #[inline(always)]
    fn from(variant: B3srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B3srcsel {
    type Ux = u8;
}
impl crate::IsEnum for B3srcsel {}
#[doc = "Field `B3SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type B3srcselR = crate::FieldReader<B3srcsel>;
impl B3srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<B3srcsel> {
        match self.bits {
            2 => Some(B3srcsel::Cmix),
            1 => Some(B3srcsel::Codc),
            0 => Some(B3srcsel::Input),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cmix(&self) -> bool {
        *self == B3srcsel::Cmix
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_codc(&self) -> bool {
        *self == B3srcsel::Codc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B3srcsel::Input
    }
}
#[doc = "Field `B3SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type B3srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, B3srcsel>;
impl<'a, REG> B3srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmix(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcsel::Cmix)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn codc(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcsel::Codc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcsel::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B4srcsel {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<B4srcsel> for u8 {
    #[inline(always)]
    fn from(variant: B4srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B4srcsel {
    type Ux = u8;
}
impl crate::IsEnum for B4srcsel {}
#[doc = "Field `B4SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type B4srcselR = crate::FieldReader<B4srcsel>;
impl B4srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<B4srcsel> {
        match self.bits {
            3 => Some(B4srcsel::Ones),
            0 => Some(B4srcsel::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == B4srcsel::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == B4srcsel::Zeros
    }
}
#[doc = "Field `B4SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type B4srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, B4srcsel>;
impl<'a, REG> B4srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(B4srcsel::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(B4srcsel::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Out1srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bde1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cmix = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Codc = 0,
}
impl From<Out1srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Out1srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Out1srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Out1srcsel {}
#[doc = "Field `OUT1SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Out1srcselR = crate::FieldReader<Out1srcsel>;
impl Out1srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Out1srcsel> {
        match self.bits {
            2 => Some(Out1srcsel::Bde1),
            1 => Some(Out1srcsel::Cmix),
            0 => Some(Out1srcsel::Codc),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bde1(&self) -> bool {
        *self == Out1srcsel::Bde1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cmix(&self) -> bool {
        *self == Out1srcsel::Cmix
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_codc(&self) -> bool {
        *self == Out1srcsel::Codc
    }
}
#[doc = "Field `OUT1SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Out1srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Out1srcsel>;
impl<'a, REG> Out1srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1(self) -> &'a mut crate::W<REG> {
        self.variant(Out1srcsel::Bde1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmix(self) -> &'a mut crate::W<REG> {
        self.variant(Out1srcsel::Cmix)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn codc(self) -> &'a mut crate::W<REG> {
        self.variant(Out1srcsel::Codc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out1passthrough {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Out1passthrough> for bool {
    #[inline(always)]
    fn from(variant: Out1passthrough) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUT1PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Out1passthroughR = crate::BitReader<Out1passthrough>;
impl Out1passthroughR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Out1passthrough {
        match self.bits {
            true => Out1passthrough::One,
            false => Out1passthrough::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Out1passthrough::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Out1passthrough::Zero
    }
}
#[doc = "Field `OUT1PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Out1passthroughW<'a, REG> = crate::BitWriter<'a, REG, Out1passthrough>;
impl<'a, REG> Out1passthroughW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Out1passthrough::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Out1passthrough::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Out2srcsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bde1 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cmix = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Codc = 0,
}
impl From<Out2srcsel> for u8 {
    #[inline(always)]
    fn from(variant: Out2srcsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Out2srcsel {
    type Ux = u8;
}
impl crate::IsEnum for Out2srcsel {}
#[doc = "Field `OUT2SRCSEL` reader - Internal. Only to be used through TI provided API."]
pub type Out2srcselR = crate::FieldReader<Out2srcsel>;
impl Out2srcselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Out2srcsel> {
        match self.bits {
            2 => Some(Out2srcsel::Bde1),
            1 => Some(Out2srcsel::Cmix),
            0 => Some(Out2srcsel::Codc),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bde1(&self) -> bool {
        *self == Out2srcsel::Bde1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cmix(&self) -> bool {
        *self == Out2srcsel::Cmix
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_codc(&self) -> bool {
        *self == Out2srcsel::Codc
    }
}
#[doc = "Field `OUT2SRCSEL` writer - Internal. Only to be used through TI provided API."]
pub type Out2srcselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Out2srcsel>;
impl<'a, REG> Out2srcselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bde1(self) -> &'a mut crate::W<REG> {
        self.variant(Out2srcsel::Bde1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmix(self) -> &'a mut crate::W<REG> {
        self.variant(Out2srcsel::Cmix)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn codc(self) -> &'a mut crate::W<REG> {
        self.variant(Out2srcsel::Codc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out2passthrough {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Out2passthrough> for bool {
    #[inline(always)]
    fn from(variant: Out2passthrough) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUT2PASSTHROUGH` reader - Internal. Only to be used through TI provided API."]
pub type Out2passthroughR = crate::BitReader<Out2passthrough>;
impl Out2passthroughR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Out2passthrough {
        match self.bits {
            true => Out2passthrough::One,
            false => Out2passthrough::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Out2passthrough::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Out2passthrough::Zero
    }
}
#[doc = "Field `OUT2PASSTHROUGH` writer - Internal. Only to be used through TI provided API."]
pub type Out2passthroughW<'a, REG> = crate::BitWriter<'a, REG, Out2passthrough>;
impl<'a, REG> Out2passthroughW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Out2passthrough::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Out2passthrough::Zero)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accen(&self) -> AccenR {
        AccenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accmode(&self) -> AccmodeR {
        AccmodeR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accperiod(&self) -> AccperiodR {
        AccperiodR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn compsel(&self) -> CompselR {
        CompselR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b1srcsel(&self) -> B1srcselR {
        B1srcselR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b2srcsel(&self) -> B2srcselR {
        B2srcselR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b3srcsel(&self) -> B3srcselR {
        B3srcselR::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b4srcsel(&self) -> B4srcselR {
        B4srcselR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out1srcsel(&self) -> Out1srcselR {
        Out1srcselR::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out1passthrough(&self) -> Out1passthroughR {
        Out1passthroughR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out2srcsel(&self) -> Out2srcselR {
        Out2srcselR::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out2passthrough(&self) -> Out2passthroughR {
        Out2passthroughR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accen(&mut self) -> AccenW<Demfexb0Demfidc0Spec> {
        AccenW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accmode(&mut self) -> AccmodeW<Demfexb0Demfidc0Spec> {
        AccmodeW::new(self, 1)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accperiod(&mut self) -> AccperiodW<Demfexb0Demfidc0Spec> {
        AccperiodW::new(self, 2)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn compsel(&mut self) -> CompselW<Demfexb0Demfidc0Spec> {
        CompselW::new(self, 4)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b1srcsel(&mut self) -> B1srcselW<Demfexb0Demfidc0Spec> {
        B1srcselW::new(self, 16)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b2srcsel(&mut self) -> B2srcselW<Demfexb0Demfidc0Spec> {
        B2srcselW::new(self, 18)
    }
    #[doc = "Bits 20:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b3srcsel(&mut self) -> B3srcselW<Demfexb0Demfidc0Spec> {
        B3srcselW::new(self, 20)
    }
    #[doc = "Bits 22:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b4srcsel(&mut self) -> B4srcselW<Demfexb0Demfidc0Spec> {
        B4srcselW::new(self, 22)
    }
    #[doc = "Bits 24:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn out1srcsel(&mut self) -> Out1srcselW<Demfexb0Demfidc0Spec> {
        Out1srcselW::new(self, 24)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn out1passthrough(&mut self) -> Out1passthroughW<Demfexb0Demfidc0Spec> {
        Out1passthroughW::new(self, 26)
    }
    #[doc = "Bits 27:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn out2srcsel(&mut self) -> Out2srcselW<Demfexb0Demfidc0Spec> {
        Out2srcselW::new(self, 27)
    }
    #[doc = "Bit 29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn out2passthrough(&mut self) -> Out2passthroughW<Demfexb0Demfidc0Spec> {
        Out2passthroughW::new(self, 29)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfexb0_demfidc0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfexb0_demfidc0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfexb0Demfidc0Spec;
impl crate::RegisterSpec for Demfexb0Demfidc0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfexb0_demfidc0::R`](R) reader structure"]
impl crate::Readable for Demfexb0Demfidc0Spec {}
#[doc = "`write(|w| ..)` method takes [`demfexb0_demfidc0::W`](W) writer structure"]
impl crate::Writable for Demfexb0Demfidc0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMFEXB0_DEMFIDC0 to value 0"]
impl crate::Resettable for Demfexb0Demfidc0Spec {
    const RESET_VALUE: u32 = 0;
}
