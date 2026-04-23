#[doc = "Register `XBAR2` reader"]
pub type R = crate::R<Xbar2Spec>;
#[doc = "Register `XBAR2` writer"]
pub type W = crate::W<Xbar2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B1srcsela {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fdiv = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Fx2fp = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Input = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<B1srcsela> for u8 {
    #[inline(always)]
    fn from(variant: B1srcsela) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B1srcsela {
    type Ux = u8;
}
impl crate::IsEnum for B1srcsela {}
#[doc = "Field `B1SRCSELA` reader - Internal. Only to be used through TI provided API."]
pub type B1srcselaR = crate::FieldReader<B1srcsela>;
impl B1srcselaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B1srcsela {
        match self.bits {
            3 => B1srcsela::Fdiv,
            2 => B1srcsela::Fx2fp,
            1 => B1srcsela::Input,
            0 => B1srcsela::Zero,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fdiv(&self) -> bool {
        *self == B1srcsela::Fdiv
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fx2fp(&self) -> bool {
        *self == B1srcsela::Fx2fp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B1srcsela::Input
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == B1srcsela::Zero
    }
}
#[doc = "Field `B1SRCSELA` writer - Internal. Only to be used through TI provided API."]
pub type B1srcselaW<'a, REG> = crate::FieldWriter<'a, REG, 2, B1srcsela, crate::Safe>;
impl<'a, REG> B1srcselaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fdiv(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsela::Fdiv)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fx2fp(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsela::Fx2fp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsela::Input)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcsela::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B1srcselb {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fdiv = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Fx2fp = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Input = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<B1srcselb> for u8 {
    #[inline(always)]
    fn from(variant: B1srcselb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B1srcselb {
    type Ux = u8;
}
impl crate::IsEnum for B1srcselb {}
#[doc = "Field `B1SRCSELB` reader - Internal. Only to be used through TI provided API."]
pub type B1srcselbR = crate::FieldReader<B1srcselb>;
impl B1srcselbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B1srcselb {
        match self.bits {
            3 => B1srcselb::Fdiv,
            2 => B1srcselb::Fx2fp,
            1 => B1srcselb::Input,
            0 => B1srcselb::Zero,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fdiv(&self) -> bool {
        *self == B1srcselb::Fdiv
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fx2fp(&self) -> bool {
        *self == B1srcselb::Fx2fp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B1srcselb::Input
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == B1srcselb::Zero
    }
}
#[doc = "Field `B1SRCSELB` writer - Internal. Only to be used through TI provided API."]
pub type B1srcselbW<'a, REG> = crate::FieldWriter<'a, REG, 2, B1srcselb, crate::Safe>;
impl<'a, REG> B1srcselbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fdiv(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcselb::Fdiv)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fx2fp(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcselb::Fx2fp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcselb::Input)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(B1srcselb::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B2srcsela {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fdiv = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Maxmin = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Input = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<B2srcsela> for u8 {
    #[inline(always)]
    fn from(variant: B2srcsela) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B2srcsela {
    type Ux = u8;
}
impl crate::IsEnum for B2srcsela {}
#[doc = "Field `B2SRCSELA` reader - Internal. Only to be used through TI provided API."]
pub type B2srcselaR = crate::FieldReader<B2srcsela>;
impl B2srcselaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B2srcsela {
        match self.bits {
            3 => B2srcsela::Fdiv,
            2 => B2srcsela::Maxmin,
            1 => B2srcsela::Input,
            0 => B2srcsela::Zero,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fdiv(&self) -> bool {
        *self == B2srcsela::Fdiv
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_maxmin(&self) -> bool {
        *self == B2srcsela::Maxmin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B2srcsela::Input
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == B2srcsela::Zero
    }
}
#[doc = "Field `B2SRCSELA` writer - Internal. Only to be used through TI provided API."]
pub type B2srcselaW<'a, REG> = crate::FieldWriter<'a, REG, 2, B2srcsela, crate::Safe>;
impl<'a, REG> B2srcselaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fdiv(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsela::Fdiv)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maxmin(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsela::Maxmin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsela::Input)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcsela::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B2srcselb {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fdiv = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Maxmin = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Input = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<B2srcselb> for u8 {
    #[inline(always)]
    fn from(variant: B2srcselb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B2srcselb {
    type Ux = u8;
}
impl crate::IsEnum for B2srcselb {}
#[doc = "Field `B2SRCSELB` reader - Internal. Only to be used through TI provided API."]
pub type B2srcselbR = crate::FieldReader<B2srcselb>;
impl B2srcselbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B2srcselb {
        match self.bits {
            3 => B2srcselb::Fdiv,
            2 => B2srcselb::Maxmin,
            1 => B2srcselb::Input,
            0 => B2srcselb::Zero,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fdiv(&self) -> bool {
        *self == B2srcselb::Fdiv
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_maxmin(&self) -> bool {
        *self == B2srcselb::Maxmin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B2srcselb::Input
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == B2srcselb::Zero
    }
}
#[doc = "Field `B2SRCSELB` writer - Internal. Only to be used through TI provided API."]
pub type B2srcselbW<'a, REG> = crate::FieldWriter<'a, REG, 2, B2srcselb, crate::Safe>;
impl<'a, REG> B2srcselbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fdiv(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcselb::Fdiv)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maxmin(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcselb::Maxmin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcselb::Input)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(B2srcselb::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B3srcsela {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fx2fp = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Maxmin = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Input = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<B3srcsela> for u8 {
    #[inline(always)]
    fn from(variant: B3srcsela) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B3srcsela {
    type Ux = u8;
}
impl crate::IsEnum for B3srcsela {}
#[doc = "Field `B3SRCSELA` reader - Internal. Only to be used through TI provided API."]
pub type B3srcselaR = crate::FieldReader<B3srcsela>;
impl B3srcselaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B3srcsela {
        match self.bits {
            3 => B3srcsela::Fx2fp,
            2 => B3srcsela::Maxmin,
            1 => B3srcsela::Input,
            0 => B3srcsela::Zero,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fx2fp(&self) -> bool {
        *self == B3srcsela::Fx2fp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_maxmin(&self) -> bool {
        *self == B3srcsela::Maxmin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B3srcsela::Input
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == B3srcsela::Zero
    }
}
#[doc = "Field `B3SRCSELA` writer - Internal. Only to be used through TI provided API."]
pub type B3srcselaW<'a, REG> = crate::FieldWriter<'a, REG, 2, B3srcsela, crate::Safe>;
impl<'a, REG> B3srcselaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fx2fp(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcsela::Fx2fp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maxmin(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcsela::Maxmin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcsela::Input)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcsela::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum B3srcselb {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fx2fp = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Maxmin = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Input = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<B3srcselb> for u8 {
    #[inline(always)]
    fn from(variant: B3srcselb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for B3srcselb {
    type Ux = u8;
}
impl crate::IsEnum for B3srcselb {}
#[doc = "Field `B3SRCSELB` reader - Internal. Only to be used through TI provided API."]
pub type B3srcselbR = crate::FieldReader<B3srcselb>;
impl B3srcselbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> B3srcselb {
        match self.bits {
            3 => B3srcselb::Fx2fp,
            2 => B3srcselb::Maxmin,
            1 => B3srcselb::Input,
            0 => B3srcselb::Zero,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fx2fp(&self) -> bool {
        *self == B3srcselb::Fx2fp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_maxmin(&self) -> bool {
        *self == B3srcselb::Maxmin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == B3srcselb::Input
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == B3srcselb::Zero
    }
}
#[doc = "Field `B3SRCSELB` writer - Internal. Only to be used through TI provided API."]
pub type B3srcselbW<'a, REG> = crate::FieldWriter<'a, REG, 2, B3srcselb, crate::Safe>;
impl<'a, REG> B3srcselbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fx2fp(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcselb::Fx2fp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maxmin(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcselb::Maxmin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcselb::Input)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(B3srcselb::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Outsrcsela {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fdiv = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Fx2fp = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Maxmin = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<Outsrcsela> for u8 {
    #[inline(always)]
    fn from(variant: Outsrcsela) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Outsrcsela {
    type Ux = u8;
}
impl crate::IsEnum for Outsrcsela {}
#[doc = "Field `OUTSRCSELA` reader - Internal. Only to be used through TI provided API."]
pub type OutsrcselaR = crate::FieldReader<Outsrcsela>;
impl OutsrcselaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Outsrcsela {
        match self.bits {
            3 => Outsrcsela::Fdiv,
            2 => Outsrcsela::Fx2fp,
            1 => Outsrcsela::Maxmin,
            0 => Outsrcsela::Input,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fdiv(&self) -> bool {
        *self == Outsrcsela::Fdiv
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fx2fp(&self) -> bool {
        *self == Outsrcsela::Fx2fp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_maxmin(&self) -> bool {
        *self == Outsrcsela::Maxmin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Outsrcsela::Input
    }
}
#[doc = "Field `OUTSRCSELA` writer - Internal. Only to be used through TI provided API."]
pub type OutsrcselaW<'a, REG> = crate::FieldWriter<'a, REG, 2, Outsrcsela, crate::Safe>;
impl<'a, REG> OutsrcselaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fdiv(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsela::Fdiv)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fx2fp(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsela::Fx2fp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maxmin(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsela::Maxmin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcsela::Input)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Outsrcselb {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Fdiv = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Fx2fp = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Maxmin = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Input = 0,
}
impl From<Outsrcselb> for u8 {
    #[inline(always)]
    fn from(variant: Outsrcselb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Outsrcselb {
    type Ux = u8;
}
impl crate::IsEnum for Outsrcselb {}
#[doc = "Field `OUTSRCSELB` reader - Internal. Only to be used through TI provided API."]
pub type OutsrcselbR = crate::FieldReader<Outsrcselb>;
impl OutsrcselbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Outsrcselb {
        match self.bits {
            3 => Outsrcselb::Fdiv,
            2 => Outsrcselb::Fx2fp,
            1 => Outsrcselb::Maxmin,
            0 => Outsrcselb::Input,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fdiv(&self) -> bool {
        *self == Outsrcselb::Fdiv
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fx2fp(&self) -> bool {
        *self == Outsrcselb::Fx2fp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_maxmin(&self) -> bool {
        *self == Outsrcselb::Maxmin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_input(&self) -> bool {
        *self == Outsrcselb::Input
    }
}
#[doc = "Field `OUTSRCSELB` writer - Internal. Only to be used through TI provided API."]
pub type OutsrcselbW<'a, REG> = crate::FieldWriter<'a, REG, 2, Outsrcselb, crate::Safe>;
impl<'a, REG> OutsrcselbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fdiv(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcselb::Fdiv)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fx2fp(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcselb::Fx2fp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maxmin(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcselb::Maxmin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn input(self) -> &'a mut crate::W<REG> {
        self.variant(Outsrcselb::Input)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b1srcsela(&self) -> B1srcselaR {
        B1srcselaR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b1srcselb(&self) -> B1srcselbR {
        B1srcselbR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b2srcsela(&self) -> B2srcselaR {
        B2srcselaR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b2srcselb(&self) -> B2srcselbR {
        B2srcselbR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b3srcsela(&self) -> B3srcselaR {
        B3srcselaR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn b3srcselb(&self) -> B3srcselbR {
        B3srcselbR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn outsrcsela(&self) -> OutsrcselaR {
        OutsrcselaR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn outsrcselb(&self) -> OutsrcselbR {
        OutsrcselbR::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b1srcsela(&mut self) -> B1srcselaW<Xbar2Spec> {
        B1srcselaW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b1srcselb(&mut self) -> B1srcselbW<Xbar2Spec> {
        B1srcselbW::new(self, 2)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b2srcsela(&mut self) -> B2srcselaW<Xbar2Spec> {
        B2srcselaW::new(self, 4)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b2srcselb(&mut self) -> B2srcselbW<Xbar2Spec> {
        B2srcselbW::new(self, 6)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b3srcsela(&mut self) -> B3srcselaW<Xbar2Spec> {
        B3srcselaW::new(self, 8)
    }
    #[doc = "Bits 10:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn b3srcselb(&mut self) -> B3srcselbW<Xbar2Spec> {
        B3srcselbW::new(self, 10)
    }
    #[doc = "Bits 12:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn outsrcsela(&mut self) -> OutsrcselaW<Xbar2Spec> {
        OutsrcselaW::new(self, 12)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn outsrcselb(&mut self) -> OutsrcselbW<Xbar2Spec> {
        OutsrcselbW::new(self, 14)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`xbar2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`xbar2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Xbar2Spec;
impl crate::RegisterSpec for Xbar2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`xbar2::R`](R) reader structure"]
impl crate::Readable for Xbar2Spec {}
#[doc = "`write(|w| ..)` method takes [`xbar2::W`](W) writer structure"]
impl crate::Writable for Xbar2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets XBAR2 to value 0"]
impl crate::Resettable for Xbar2Spec {
    const RESET_VALUE: u32 = 0;
}
