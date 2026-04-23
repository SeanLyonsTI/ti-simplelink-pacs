#[doc = "Register `DTBMUXCFG1` reader"]
pub type R = crate::R<Dtbmuxcfg1Spec>;
#[doc = "Register `DTBMUXCFG1` writer"]
pub type W = crate::W<Dtbmuxcfg1Spec>;
#[doc = "Select bits for DTBL2 first mux\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl2sel0 {
    #[doc = "3: Selects DTB\\[15:12\\]"]
    Val3 = 3,
    #[doc = "2: Selects DTB\\[11:8\\]"]
    Val2 = 2,
    #[doc = "1: Selects DTB\\[7:4\\]"]
    Val1 = 1,
    #[doc = "0: Selects DTB\\[3:0\\]"]
    Val0 = 0,
}
impl From<Dtbl2sel0> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl2sel0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl2sel0 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl2sel0 {}
#[doc = "Field `DTBL2SEL0` reader - Select bits for DTBL2 first mux"]
pub type Dtbl2sel0R = crate::FieldReader<Dtbl2sel0>;
impl Dtbl2sel0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtbl2sel0 {
        match self.bits {
            3 => Dtbl2sel0::Val3,
            2 => Dtbl2sel0::Val2,
            1 => Dtbl2sel0::Val1,
            0 => Dtbl2sel0::Val0,
            _ => unreachable!(),
        }
    }
    #[doc = "Selects DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn is_val3(&self) -> bool {
        *self == Dtbl2sel0::Val3
    }
    #[doc = "Selects DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl2sel0::Val2
    }
    #[doc = "Selects DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl2sel0::Val1
    }
    #[doc = "Selects DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl2sel0::Val0
    }
}
#[doc = "Field `DTBL2SEL0` writer - Select bits for DTBL2 first mux"]
pub type Dtbl2sel0W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl2sel0, crate::Safe>;
impl<'a, REG> Dtbl2sel0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn val3(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel0::Val3)
    }
    #[doc = "Selects DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel0::Val2)
    }
    #[doc = "Selects DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel0::Val1)
    }
    #[doc = "Selects DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel0::Val0)
    }
}
#[doc = "Select bits for DTBL2 second mux\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl2sel1 {
    #[doc = "3: Selects DTB\\[15:12\\]"]
    Val3 = 3,
    #[doc = "2: Selects DTB\\[11:8\\]"]
    Val2 = 2,
    #[doc = "1: Selects DTB\\[7:4\\]"]
    Val1 = 1,
    #[doc = "0: Selects DTB\\[3:0\\]"]
    Val0 = 0,
}
impl From<Dtbl2sel1> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl2sel1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl2sel1 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl2sel1 {}
#[doc = "Field `DTBL2SEL1` reader - Select bits for DTBL2 second mux"]
pub type Dtbl2sel1R = crate::FieldReader<Dtbl2sel1>;
impl Dtbl2sel1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtbl2sel1 {
        match self.bits {
            3 => Dtbl2sel1::Val3,
            2 => Dtbl2sel1::Val2,
            1 => Dtbl2sel1::Val1,
            0 => Dtbl2sel1::Val0,
            _ => unreachable!(),
        }
    }
    #[doc = "Selects DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn is_val3(&self) -> bool {
        *self == Dtbl2sel1::Val3
    }
    #[doc = "Selects DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl2sel1::Val2
    }
    #[doc = "Selects DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl2sel1::Val1
    }
    #[doc = "Selects DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl2sel1::Val0
    }
}
#[doc = "Field `DTBL2SEL1` writer - Select bits for DTBL2 second mux"]
pub type Dtbl2sel1W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl2sel1, crate::Safe>;
impl<'a, REG> Dtbl2sel1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn val3(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel1::Val3)
    }
    #[doc = "Selects DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel1::Val2)
    }
    #[doc = "Selects DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel1::Val1)
    }
    #[doc = "Selects DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel1::Val0)
    }
}
#[doc = "Select bits for DTBL2 third mux\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl2sel2 {
    #[doc = "3: Selects DTBL0 fourth mux output"]
    Val3 = 3,
    #[doc = "2: Selects DTBL0 third mux output"]
    Val2 = 2,
    #[doc = "1: Selects DTBL0 second mux output"]
    Val1 = 1,
    #[doc = "0: Selects DTBL0 first mux output"]
    Val0 = 0,
}
impl From<Dtbl2sel2> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl2sel2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl2sel2 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl2sel2 {}
#[doc = "Field `DTBL2SEL2` reader - Select bits for DTBL2 third mux"]
pub type Dtbl2sel2R = crate::FieldReader<Dtbl2sel2>;
impl Dtbl2sel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtbl2sel2 {
        match self.bits {
            3 => Dtbl2sel2::Val3,
            2 => Dtbl2sel2::Val2,
            1 => Dtbl2sel2::Val1,
            0 => Dtbl2sel2::Val0,
            _ => unreachable!(),
        }
    }
    #[doc = "Selects DTBL0 fourth mux output"]
    #[inline(always)]
    pub fn is_val3(&self) -> bool {
        *self == Dtbl2sel2::Val3
    }
    #[doc = "Selects DTBL0 third mux output"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl2sel2::Val2
    }
    #[doc = "Selects DTBL0 second mux output"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl2sel2::Val1
    }
    #[doc = "Selects DTBL0 first mux output"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl2sel2::Val0
    }
}
#[doc = "Field `DTBL2SEL2` writer - Select bits for DTBL2 third mux"]
pub type Dtbl2sel2W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl2sel2, crate::Safe>;
impl<'a, REG> Dtbl2sel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTBL0 fourth mux output"]
    #[inline(always)]
    pub fn val3(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel2::Val3)
    }
    #[doc = "Selects DTBL0 third mux output"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel2::Val2)
    }
    #[doc = "Selects DTBL0 second mux output"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel2::Val1)
    }
    #[doc = "Selects DTBL0 first mux output"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel2::Val0)
    }
}
#[doc = "Select bits for DTBL2 fourth mux\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl2sel3 {
    #[doc = "3: Selects DTBL1 fourth mux output"]
    Val3 = 3,
    #[doc = "2: Selects DTBL1 third mux output"]
    Val2 = 2,
    #[doc = "1: Selects DTBL1 second mux output"]
    Val1 = 1,
    #[doc = "0: Selects DTBL1 first mux output"]
    Val0 = 0,
}
impl From<Dtbl2sel3> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl2sel3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl2sel3 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl2sel3 {}
#[doc = "Field `DTBL2SEL3` reader - Select bits for DTBL2 fourth mux"]
pub type Dtbl2sel3R = crate::FieldReader<Dtbl2sel3>;
impl Dtbl2sel3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtbl2sel3 {
        match self.bits {
            3 => Dtbl2sel3::Val3,
            2 => Dtbl2sel3::Val2,
            1 => Dtbl2sel3::Val1,
            0 => Dtbl2sel3::Val0,
            _ => unreachable!(),
        }
    }
    #[doc = "Selects DTBL1 fourth mux output"]
    #[inline(always)]
    pub fn is_val3(&self) -> bool {
        *self == Dtbl2sel3::Val3
    }
    #[doc = "Selects DTBL1 third mux output"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl2sel3::Val2
    }
    #[doc = "Selects DTBL1 second mux output"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl2sel3::Val1
    }
    #[doc = "Selects DTBL1 first mux output"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl2sel3::Val0
    }
}
#[doc = "Field `DTBL2SEL3` writer - Select bits for DTBL2 fourth mux"]
pub type Dtbl2sel3W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl2sel3, crate::Safe>;
impl<'a, REG> Dtbl2sel3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTBL1 fourth mux output"]
    #[inline(always)]
    pub fn val3(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel3::Val3)
    }
    #[doc = "Selects DTBL1 third mux output"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel3::Val2)
    }
    #[doc = "Selects DTBL1 second mux output"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel3::Val1)
    }
    #[doc = "Selects DTBL1 first mux output"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl2sel3::Val0)
    }
}
#[doc = "Select bits for DTBL3 first mux\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl3sel0 {
    #[doc = "3: Selects DTBL2 fourth mux output"]
    Val3 = 3,
    #[doc = "2: Selects DTBL2 third mux output"]
    Val2 = 2,
    #[doc = "1: Selects DTBL2 second mux output"]
    Val1 = 1,
    #[doc = "0: Selects DTBL2 first mux output"]
    Val0 = 0,
}
impl From<Dtbl3sel0> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl3sel0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl3sel0 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl3sel0 {}
#[doc = "Field `DTBL3SEL0` reader - Select bits for DTBL3 first mux"]
pub type Dtbl3sel0R = crate::FieldReader<Dtbl3sel0>;
impl Dtbl3sel0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtbl3sel0 {
        match self.bits {
            3 => Dtbl3sel0::Val3,
            2 => Dtbl3sel0::Val2,
            1 => Dtbl3sel0::Val1,
            0 => Dtbl3sel0::Val0,
            _ => unreachable!(),
        }
    }
    #[doc = "Selects DTBL2 fourth mux output"]
    #[inline(always)]
    pub fn is_val3(&self) -> bool {
        *self == Dtbl3sel0::Val3
    }
    #[doc = "Selects DTBL2 third mux output"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl3sel0::Val2
    }
    #[doc = "Selects DTBL2 second mux output"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl3sel0::Val1
    }
    #[doc = "Selects DTBL2 first mux output"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl3sel0::Val0
    }
}
#[doc = "Field `DTBL3SEL0` writer - Select bits for DTBL3 first mux"]
pub type Dtbl3sel0W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl3sel0, crate::Safe>;
impl<'a, REG> Dtbl3sel0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTBL2 fourth mux output"]
    #[inline(always)]
    pub fn val3(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel0::Val3)
    }
    #[doc = "Selects DTBL2 third mux output"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel0::Val2)
    }
    #[doc = "Selects DTBL2 second mux output"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel0::Val1)
    }
    #[doc = "Selects DTBL2 first mux output"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel0::Val0)
    }
}
#[doc = "Select bits for DTBL3 second mux\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl3sel1 {
    #[doc = "3: Selects DTBL2 fourth mux output"]
    Val3 = 3,
    #[doc = "2: Selects DTBL2 third mux output"]
    Val2 = 2,
    #[doc = "1: Selects DTBL2 second mux output"]
    Val1 = 1,
    #[doc = "0: Selects DTBL2 first mux output"]
    Val0 = 0,
}
impl From<Dtbl3sel1> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl3sel1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl3sel1 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl3sel1 {}
#[doc = "Field `DTBL3SEL1` reader - Select bits for DTBL3 second mux"]
pub type Dtbl3sel1R = crate::FieldReader<Dtbl3sel1>;
impl Dtbl3sel1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtbl3sel1 {
        match self.bits {
            3 => Dtbl3sel1::Val3,
            2 => Dtbl3sel1::Val2,
            1 => Dtbl3sel1::Val1,
            0 => Dtbl3sel1::Val0,
            _ => unreachable!(),
        }
    }
    #[doc = "Selects DTBL2 fourth mux output"]
    #[inline(always)]
    pub fn is_val3(&self) -> bool {
        *self == Dtbl3sel1::Val3
    }
    #[doc = "Selects DTBL2 third mux output"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl3sel1::Val2
    }
    #[doc = "Selects DTBL2 second mux output"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl3sel1::Val1
    }
    #[doc = "Selects DTBL2 first mux output"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl3sel1::Val0
    }
}
#[doc = "Field `DTBL3SEL1` writer - Select bits for DTBL3 second mux"]
pub type Dtbl3sel1W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl3sel1, crate::Safe>;
impl<'a, REG> Dtbl3sel1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTBL2 fourth mux output"]
    #[inline(always)]
    pub fn val3(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel1::Val3)
    }
    #[doc = "Selects DTBL2 third mux output"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel1::Val2)
    }
    #[doc = "Selects DTBL2 second mux output"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel1::Val1)
    }
    #[doc = "Selects DTBL2 first mux output"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel1::Val0)
    }
}
#[doc = "Select bits for DTBL3 third mux\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl3sel2 {
    #[doc = "3: Selects DTBL2 fourth mux output"]
    Val3 = 3,
    #[doc = "2: Selects DTBL2 third mux output"]
    Val2 = 2,
    #[doc = "1: Selects DTBL2 second mux output"]
    Val1 = 1,
    #[doc = "0: Selects DTBL2 first mux output"]
    Val0 = 0,
}
impl From<Dtbl3sel2> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl3sel2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl3sel2 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl3sel2 {}
#[doc = "Field `DTBL3SEL2` reader - Select bits for DTBL3 third mux"]
pub type Dtbl3sel2R = crate::FieldReader<Dtbl3sel2>;
impl Dtbl3sel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtbl3sel2 {
        match self.bits {
            3 => Dtbl3sel2::Val3,
            2 => Dtbl3sel2::Val2,
            1 => Dtbl3sel2::Val1,
            0 => Dtbl3sel2::Val0,
            _ => unreachable!(),
        }
    }
    #[doc = "Selects DTBL2 fourth mux output"]
    #[inline(always)]
    pub fn is_val3(&self) -> bool {
        *self == Dtbl3sel2::Val3
    }
    #[doc = "Selects DTBL2 third mux output"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl3sel2::Val2
    }
    #[doc = "Selects DTBL2 second mux output"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl3sel2::Val1
    }
    #[doc = "Selects DTBL2 first mux output"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl3sel2::Val0
    }
}
#[doc = "Field `DTBL3SEL2` writer - Select bits for DTBL3 third mux"]
pub type Dtbl3sel2W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl3sel2, crate::Safe>;
impl<'a, REG> Dtbl3sel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTBL2 fourth mux output"]
    #[inline(always)]
    pub fn val3(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel2::Val3)
    }
    #[doc = "Selects DTBL2 third mux output"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel2::Val2)
    }
    #[doc = "Selects DTBL2 second mux output"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel2::Val1)
    }
    #[doc = "Selects DTBL2 first mux output"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel2::Val0)
    }
}
#[doc = "Select bits for DTBL3 fourth mux\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl3sel3 {
    #[doc = "3: Selects DTBL2 fourth mux output"]
    Val3 = 3,
    #[doc = "2: Selects DTBL2 third mux output"]
    Val2 = 2,
    #[doc = "1: Selects DTBL2 second mux output"]
    Val1 = 1,
    #[doc = "0: Selects DTBL2 first mux output"]
    Val0 = 0,
}
impl From<Dtbl3sel3> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl3sel3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl3sel3 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl3sel3 {}
#[doc = "Field `DTBL3SEL3` reader - Select bits for DTBL3 fourth mux"]
pub type Dtbl3sel3R = crate::FieldReader<Dtbl3sel3>;
impl Dtbl3sel3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtbl3sel3 {
        match self.bits {
            3 => Dtbl3sel3::Val3,
            2 => Dtbl3sel3::Val2,
            1 => Dtbl3sel3::Val1,
            0 => Dtbl3sel3::Val0,
            _ => unreachable!(),
        }
    }
    #[doc = "Selects DTBL2 fourth mux output"]
    #[inline(always)]
    pub fn is_val3(&self) -> bool {
        *self == Dtbl3sel3::Val3
    }
    #[doc = "Selects DTBL2 third mux output"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl3sel3::Val2
    }
    #[doc = "Selects DTBL2 second mux output"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl3sel3::Val1
    }
    #[doc = "Selects DTBL2 first mux output"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl3sel3::Val0
    }
}
#[doc = "Field `DTBL3SEL3` writer - Select bits for DTBL3 fourth mux"]
pub type Dtbl3sel3W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl3sel3, crate::Safe>;
impl<'a, REG> Dtbl3sel3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTBL2 fourth mux output"]
    #[inline(always)]
    pub fn val3(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel3::Val3)
    }
    #[doc = "Selects DTBL2 third mux output"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel3::Val2)
    }
    #[doc = "Selects DTBL2 second mux output"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel3::Val1)
    }
    #[doc = "Selects DTBL2 first mux output"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl3sel3::Val0)
    }
}
impl R {
    #[doc = "Bits 0:1 - Select bits for DTBL2 first mux"]
    #[inline(always)]
    pub fn dtbl2sel0(&self) -> Dtbl2sel0R {
        Dtbl2sel0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - Select bits for DTBL2 second mux"]
    #[inline(always)]
    pub fn dtbl2sel1(&self) -> Dtbl2sel1R {
        Dtbl2sel1R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Select bits for DTBL2 third mux"]
    #[inline(always)]
    pub fn dtbl2sel2(&self) -> Dtbl2sel2R {
        Dtbl2sel2R::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Select bits for DTBL2 fourth mux"]
    #[inline(always)]
    pub fn dtbl2sel3(&self) -> Dtbl2sel3R {
        Dtbl2sel3R::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Select bits for DTBL3 first mux"]
    #[inline(always)]
    pub fn dtbl3sel0(&self) -> Dtbl3sel0R {
        Dtbl3sel0R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Select bits for DTBL3 second mux"]
    #[inline(always)]
    pub fn dtbl3sel1(&self) -> Dtbl3sel1R {
        Dtbl3sel1R::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 24:25 - Select bits for DTBL3 third mux"]
    #[inline(always)]
    pub fn dtbl3sel2(&self) -> Dtbl3sel2R {
        Dtbl3sel2R::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 28:29 - Select bits for DTBL3 fourth mux"]
    #[inline(always)]
    pub fn dtbl3sel3(&self) -> Dtbl3sel3R {
        Dtbl3sel3R::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Select bits for DTBL2 first mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl2sel0(&mut self) -> Dtbl2sel0W<Dtbmuxcfg1Spec> {
        Dtbl2sel0W::new(self, 0)
    }
    #[doc = "Bits 4:5 - Select bits for DTBL2 second mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl2sel1(&mut self) -> Dtbl2sel1W<Dtbmuxcfg1Spec> {
        Dtbl2sel1W::new(self, 4)
    }
    #[doc = "Bits 8:9 - Select bits for DTBL2 third mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl2sel2(&mut self) -> Dtbl2sel2W<Dtbmuxcfg1Spec> {
        Dtbl2sel2W::new(self, 8)
    }
    #[doc = "Bits 12:13 - Select bits for DTBL2 fourth mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl2sel3(&mut self) -> Dtbl2sel3W<Dtbmuxcfg1Spec> {
        Dtbl2sel3W::new(self, 12)
    }
    #[doc = "Bits 16:17 - Select bits for DTBL3 first mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl3sel0(&mut self) -> Dtbl3sel0W<Dtbmuxcfg1Spec> {
        Dtbl3sel0W::new(self, 16)
    }
    #[doc = "Bits 20:21 - Select bits for DTBL3 second mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl3sel1(&mut self) -> Dtbl3sel1W<Dtbmuxcfg1Spec> {
        Dtbl3sel1W::new(self, 20)
    }
    #[doc = "Bits 24:25 - Select bits for DTBL3 third mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl3sel2(&mut self) -> Dtbl3sel2W<Dtbmuxcfg1Spec> {
        Dtbl3sel2W::new(self, 24)
    }
    #[doc = "Bits 28:29 - Select bits for DTBL3 fourth mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl3sel3(&mut self) -> Dtbl3sel3W<Dtbmuxcfg1Spec> {
        Dtbl3sel3W::new(self, 28)
    }
}
#[doc = "DTB mux configuration 1 register. This register is used to configure DTB level 2 and level 3 mux layers.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtbmuxcfg1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtbmuxcfg1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtbmuxcfg1Spec;
impl crate::RegisterSpec for Dtbmuxcfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtbmuxcfg1::R`](R) reader structure"]
impl crate::Readable for Dtbmuxcfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`dtbmuxcfg1::W`](W) writer structure"]
impl crate::Writable for Dtbmuxcfg1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTBMUXCFG1 to value 0x3210_3210"]
impl crate::Resettable for Dtbmuxcfg1Spec {
    const RESET_VALUE: u32 = 0x3210_3210;
}
