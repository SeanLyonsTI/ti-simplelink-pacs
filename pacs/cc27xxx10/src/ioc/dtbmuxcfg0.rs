#[doc = "Register `DTBMUXCFG0` reader"]
pub type R = crate::R<Dtbmuxcfg0Spec>;
#[doc = "Register `DTBMUXCFG0` writer"]
pub type W = crate::W<Dtbmuxcfg0Spec>;
#[doc = "Select bits for DTBL0 first mux\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl0sel0 {
    #[doc = "2: Selects DTB\\[3:0\\]"]
    Val2 = 2,
    #[doc = "1: Selects CKMD DTB\\[3:0\\]"]
    Val1 = 1,
    #[doc = "0: Selects PMCTL DTB\\[3:0\\]"]
    Val0 = 0,
}
impl From<Dtbl0sel0> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl0sel0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl0sel0 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl0sel0 {}
#[doc = "Field `DTBL0SEL0` reader - Select bits for DTBL0 first mux"]
pub type Dtbl0sel0R = crate::FieldReader<Dtbl0sel0>;
impl Dtbl0sel0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dtbl0sel0> {
        match self.bits {
            2 => Some(Dtbl0sel0::Val2),
            1 => Some(Dtbl0sel0::Val1),
            0 => Some(Dtbl0sel0::Val0),
            _ => None,
        }
    }
    #[doc = "Selects DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl0sel0::Val2
    }
    #[doc = "Selects CKMD DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl0sel0::Val1
    }
    #[doc = "Selects PMCTL DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl0sel0::Val0
    }
}
#[doc = "Field `DTBL0SEL0` writer - Select bits for DTBL0 first mux"]
pub type Dtbl0sel0W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl0sel0>;
impl<'a, REG> Dtbl0sel0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel0::Val2)
    }
    #[doc = "Selects CKMD DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel0::Val1)
    }
    #[doc = "Selects PMCTL DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel0::Val0)
    }
}
#[doc = "Select bits for DTBL0 second mux\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl0sel1 {
    #[doc = "2: Selects DTB\\[7:4\\]"]
    Val2 = 2,
    #[doc = "1: Selects CKMD DTB\\[7:4\\]"]
    Val1 = 1,
    #[doc = "0: Selects PMCTL DTB\\[7:4\\]"]
    Val0 = 0,
}
impl From<Dtbl0sel1> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl0sel1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl0sel1 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl0sel1 {}
#[doc = "Field `DTBL0SEL1` reader - Select bits for DTBL0 second mux"]
pub type Dtbl0sel1R = crate::FieldReader<Dtbl0sel1>;
impl Dtbl0sel1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dtbl0sel1> {
        match self.bits {
            2 => Some(Dtbl0sel1::Val2),
            1 => Some(Dtbl0sel1::Val1),
            0 => Some(Dtbl0sel1::Val0),
            _ => None,
        }
    }
    #[doc = "Selects DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl0sel1::Val2
    }
    #[doc = "Selects CKMD DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl0sel1::Val1
    }
    #[doc = "Selects PMCTL DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl0sel1::Val0
    }
}
#[doc = "Field `DTBL0SEL1` writer - Select bits for DTBL0 second mux"]
pub type Dtbl0sel1W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl0sel1>;
impl<'a, REG> Dtbl0sel1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel1::Val2)
    }
    #[doc = "Selects CKMD DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel1::Val1)
    }
    #[doc = "Selects PMCTL DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel1::Val0)
    }
}
#[doc = "Select bits for DTBL0 third mux\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl0sel2 {
    #[doc = "2: Selects DTB\\[11:8\\]"]
    Val2 = 2,
    #[doc = "1: Selects CKMD DTB\\[11:8\\]"]
    Val1 = 1,
    #[doc = "0: Selects PMCTL DTB\\[11:8\\]"]
    Val0 = 0,
}
impl From<Dtbl0sel2> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl0sel2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl0sel2 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl0sel2 {}
#[doc = "Field `DTBL0SEL2` reader - Select bits for DTBL0 third mux"]
pub type Dtbl0sel2R = crate::FieldReader<Dtbl0sel2>;
impl Dtbl0sel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dtbl0sel2> {
        match self.bits {
            2 => Some(Dtbl0sel2::Val2),
            1 => Some(Dtbl0sel2::Val1),
            0 => Some(Dtbl0sel2::Val0),
            _ => None,
        }
    }
    #[doc = "Selects DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl0sel2::Val2
    }
    #[doc = "Selects CKMD DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl0sel2::Val1
    }
    #[doc = "Selects PMCTL DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl0sel2::Val0
    }
}
#[doc = "Field `DTBL0SEL2` writer - Select bits for DTBL0 third mux"]
pub type Dtbl0sel2W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl0sel2>;
impl<'a, REG> Dtbl0sel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel2::Val2)
    }
    #[doc = "Selects CKMD DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel2::Val1)
    }
    #[doc = "Selects PMCTL DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel2::Val0)
    }
}
#[doc = "Select bits for DTBL0 fourth mux\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl0sel3 {
    #[doc = "2: Selects DTB\\[15:12\\]"]
    Val2 = 2,
    #[doc = "1: Selects CKMD DTB\\[15:12\\]"]
    Val1 = 1,
    #[doc = "0: Selects PMCTL DTB\\[15:12\\]"]
    Val0 = 0,
}
impl From<Dtbl0sel3> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl0sel3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl0sel3 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl0sel3 {}
#[doc = "Field `DTBL0SEL3` reader - Select bits for DTBL0 fourth mux"]
pub type Dtbl0sel3R = crate::FieldReader<Dtbl0sel3>;
impl Dtbl0sel3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dtbl0sel3> {
        match self.bits {
            2 => Some(Dtbl0sel3::Val2),
            1 => Some(Dtbl0sel3::Val1),
            0 => Some(Dtbl0sel3::Val0),
            _ => None,
        }
    }
    #[doc = "Selects DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl0sel3::Val2
    }
    #[doc = "Selects CKMD DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl0sel3::Val1
    }
    #[doc = "Selects PMCTL DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl0sel3::Val0
    }
}
#[doc = "Field `DTBL0SEL3` writer - Select bits for DTBL0 fourth mux"]
pub type Dtbl0sel3W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl0sel3>;
impl<'a, REG> Dtbl0sel3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel3::Val2)
    }
    #[doc = "Selects CKMD DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel3::Val1)
    }
    #[doc = "Selects PMCTL DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl0sel3::Val0)
    }
}
#[doc = "Select bits for DTBL1 first mux\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl1sel0 {
    #[doc = "2: Selects DTB\\[3:0\\]"]
    Val2 = 2,
    #[doc = "1: Selects CKMD DTB\\[3:0\\]"]
    Val1 = 1,
    #[doc = "0: Selects PMCTL DTB\\[3:0\\]"]
    Val0 = 0,
}
impl From<Dtbl1sel0> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl1sel0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl1sel0 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl1sel0 {}
#[doc = "Field `DTBL1SEL0` reader - Select bits for DTBL1 first mux"]
pub type Dtbl1sel0R = crate::FieldReader<Dtbl1sel0>;
impl Dtbl1sel0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dtbl1sel0> {
        match self.bits {
            2 => Some(Dtbl1sel0::Val2),
            1 => Some(Dtbl1sel0::Val1),
            0 => Some(Dtbl1sel0::Val0),
            _ => None,
        }
    }
    #[doc = "Selects DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl1sel0::Val2
    }
    #[doc = "Selects CKMD DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl1sel0::Val1
    }
    #[doc = "Selects PMCTL DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl1sel0::Val0
    }
}
#[doc = "Field `DTBL1SEL0` writer - Select bits for DTBL1 first mux"]
pub type Dtbl1sel0W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl1sel0>;
impl<'a, REG> Dtbl1sel0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel0::Val2)
    }
    #[doc = "Selects CKMD DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel0::Val1)
    }
    #[doc = "Selects PMCTL DTB\\[3:0\\]"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel0::Val0)
    }
}
#[doc = "Select bits for DTBL1 second mux\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl1sel1 {
    #[doc = "2: Selects DTB\\[7:4\\]"]
    Val2 = 2,
    #[doc = "1: Selects CKMD DTB\\[7:4\\]"]
    Val1 = 1,
    #[doc = "0: Selects PMCTL DTB\\[7:4\\]"]
    Val0 = 0,
}
impl From<Dtbl1sel1> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl1sel1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl1sel1 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl1sel1 {}
#[doc = "Field `DTBL1SEL1` reader - Select bits for DTBL1 second mux"]
pub type Dtbl1sel1R = crate::FieldReader<Dtbl1sel1>;
impl Dtbl1sel1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dtbl1sel1> {
        match self.bits {
            2 => Some(Dtbl1sel1::Val2),
            1 => Some(Dtbl1sel1::Val1),
            0 => Some(Dtbl1sel1::Val0),
            _ => None,
        }
    }
    #[doc = "Selects DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl1sel1::Val2
    }
    #[doc = "Selects CKMD DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl1sel1::Val1
    }
    #[doc = "Selects PMCTL DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl1sel1::Val0
    }
}
#[doc = "Field `DTBL1SEL1` writer - Select bits for DTBL1 second mux"]
pub type Dtbl1sel1W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl1sel1>;
impl<'a, REG> Dtbl1sel1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel1::Val2)
    }
    #[doc = "Selects CKMD DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel1::Val1)
    }
    #[doc = "Selects PMCTL DTB\\[7:4\\]"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel1::Val0)
    }
}
#[doc = "Select bits for DTBL1 third mux\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl1sel2 {
    #[doc = "2: Selects DTB\\[11:8\\]"]
    Val2 = 2,
    #[doc = "1: Selects CKMD DTB\\[11:8\\]"]
    Val1 = 1,
    #[doc = "0: Selects PMCTL DTB\\[11:8\\]"]
    Val0 = 0,
}
impl From<Dtbl1sel2> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl1sel2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl1sel2 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl1sel2 {}
#[doc = "Field `DTBL1SEL2` reader - Select bits for DTBL1 third mux"]
pub type Dtbl1sel2R = crate::FieldReader<Dtbl1sel2>;
impl Dtbl1sel2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dtbl1sel2> {
        match self.bits {
            2 => Some(Dtbl1sel2::Val2),
            1 => Some(Dtbl1sel2::Val1),
            0 => Some(Dtbl1sel2::Val0),
            _ => None,
        }
    }
    #[doc = "Selects DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl1sel2::Val2
    }
    #[doc = "Selects CKMD DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl1sel2::Val1
    }
    #[doc = "Selects PMCTL DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl1sel2::Val0
    }
}
#[doc = "Field `DTBL1SEL2` writer - Select bits for DTBL1 third mux"]
pub type Dtbl1sel2W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl1sel2>;
impl<'a, REG> Dtbl1sel2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel2::Val2)
    }
    #[doc = "Selects CKMD DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel2::Val1)
    }
    #[doc = "Selects PMCTL DTB\\[11:8\\]"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel2::Val0)
    }
}
#[doc = "Select bits for DTBL1 fourth mux\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dtbl1sel3 {
    #[doc = "2: Selects DTB\\[15:12\\]"]
    Val2 = 2,
    #[doc = "1: Selects CKMD DTB\\[15:12\\]"]
    Val1 = 1,
    #[doc = "0: Selects PMCTL DTB\\[15:12\\]"]
    Val0 = 0,
}
impl From<Dtbl1sel3> for u8 {
    #[inline(always)]
    fn from(variant: Dtbl1sel3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dtbl1sel3 {
    type Ux = u8;
}
impl crate::IsEnum for Dtbl1sel3 {}
#[doc = "Field `DTBL1SEL3` reader - Select bits for DTBL1 fourth mux"]
pub type Dtbl1sel3R = crate::FieldReader<Dtbl1sel3>;
impl Dtbl1sel3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dtbl1sel3> {
        match self.bits {
            2 => Some(Dtbl1sel3::Val2),
            1 => Some(Dtbl1sel3::Val1),
            0 => Some(Dtbl1sel3::Val0),
            _ => None,
        }
    }
    #[doc = "Selects DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn is_val2(&self) -> bool {
        *self == Dtbl1sel3::Val2
    }
    #[doc = "Selects CKMD DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn is_val1(&self) -> bool {
        *self == Dtbl1sel3::Val1
    }
    #[doc = "Selects PMCTL DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn is_val0(&self) -> bool {
        *self == Dtbl1sel3::Val0
    }
}
#[doc = "Field `DTBL1SEL3` writer - Select bits for DTBL1 fourth mux"]
pub type Dtbl1sel3W<'a, REG> = crate::FieldWriter<'a, REG, 2, Dtbl1sel3>;
impl<'a, REG> Dtbl1sel3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Selects DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn val2(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel3::Val2)
    }
    #[doc = "Selects CKMD DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn val1(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel3::Val1)
    }
    #[doc = "Selects PMCTL DTB\\[15:12\\]"]
    #[inline(always)]
    pub fn val0(self) -> &'a mut crate::W<REG> {
        self.variant(Dtbl1sel3::Val0)
    }
}
impl R {
    #[doc = "Bits 0:1 - Select bits for DTBL0 first mux"]
    #[inline(always)]
    pub fn dtbl0sel0(&self) -> Dtbl0sel0R {
        Dtbl0sel0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - Select bits for DTBL0 second mux"]
    #[inline(always)]
    pub fn dtbl0sel1(&self) -> Dtbl0sel1R {
        Dtbl0sel1R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Select bits for DTBL0 third mux"]
    #[inline(always)]
    pub fn dtbl0sel2(&self) -> Dtbl0sel2R {
        Dtbl0sel2R::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Select bits for DTBL0 fourth mux"]
    #[inline(always)]
    pub fn dtbl0sel3(&self) -> Dtbl0sel3R {
        Dtbl0sel3R::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Select bits for DTBL1 first mux"]
    #[inline(always)]
    pub fn dtbl1sel0(&self) -> Dtbl1sel0R {
        Dtbl1sel0R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Select bits for DTBL1 second mux"]
    #[inline(always)]
    pub fn dtbl1sel1(&self) -> Dtbl1sel1R {
        Dtbl1sel1R::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 24:25 - Select bits for DTBL1 third mux"]
    #[inline(always)]
    pub fn dtbl1sel2(&self) -> Dtbl1sel2R {
        Dtbl1sel2R::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 28:29 - Select bits for DTBL1 fourth mux"]
    #[inline(always)]
    pub fn dtbl1sel3(&self) -> Dtbl1sel3R {
        Dtbl1sel3R::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Select bits for DTBL0 first mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl0sel0(&mut self) -> Dtbl0sel0W<Dtbmuxcfg0Spec> {
        Dtbl0sel0W::new(self, 0)
    }
    #[doc = "Bits 4:5 - Select bits for DTBL0 second mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl0sel1(&mut self) -> Dtbl0sel1W<Dtbmuxcfg0Spec> {
        Dtbl0sel1W::new(self, 4)
    }
    #[doc = "Bits 8:9 - Select bits for DTBL0 third mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl0sel2(&mut self) -> Dtbl0sel2W<Dtbmuxcfg0Spec> {
        Dtbl0sel2W::new(self, 8)
    }
    #[doc = "Bits 12:13 - Select bits for DTBL0 fourth mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl0sel3(&mut self) -> Dtbl0sel3W<Dtbmuxcfg0Spec> {
        Dtbl0sel3W::new(self, 12)
    }
    #[doc = "Bits 16:17 - Select bits for DTBL1 first mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl1sel0(&mut self) -> Dtbl1sel0W<Dtbmuxcfg0Spec> {
        Dtbl1sel0W::new(self, 16)
    }
    #[doc = "Bits 20:21 - Select bits for DTBL1 second mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl1sel1(&mut self) -> Dtbl1sel1W<Dtbmuxcfg0Spec> {
        Dtbl1sel1W::new(self, 20)
    }
    #[doc = "Bits 24:25 - Select bits for DTBL1 third mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl1sel2(&mut self) -> Dtbl1sel2W<Dtbmuxcfg0Spec> {
        Dtbl1sel2W::new(self, 24)
    }
    #[doc = "Bits 28:29 - Select bits for DTBL1 fourth mux"]
    #[inline(always)]
    #[must_use]
    pub fn dtbl1sel3(&mut self) -> Dtbl1sel3W<Dtbmuxcfg0Spec> {
        Dtbl1sel3W::new(self, 28)
    }
}
#[doc = "DTB mux configuration 0 register. This register is used to configure DTB level 0 and level 1 mux layers.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtbmuxcfg0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtbmuxcfg0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dtbmuxcfg0Spec;
impl crate::RegisterSpec for Dtbmuxcfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtbmuxcfg0::R`](R) reader structure"]
impl crate::Readable for Dtbmuxcfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`dtbmuxcfg0::W`](W) writer structure"]
impl crate::Writable for Dtbmuxcfg0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTBMUXCFG0 to value 0x2222_2222"]
impl crate::Resettable for Dtbmuxcfg0Spec {
    const RESET_VALUE: u32 = 0x2222_2222;
}
