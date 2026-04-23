#[doc = "Register `DCOLDO1_DCOLDO0` reader"]
pub type R = crate::R<Dcoldo1Dcoldo0Spec>;
#[doc = "Register `DCOLDO1_DCOLDO0` writer"]
pub type W = crate::W<Dcoldo1Dcoldo0Spec>;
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
pub enum Bypboth {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bypboth> for bool {
    #[inline(always)]
    fn from(variant: Bypboth) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BYPBOTH` reader - Internal. Only to be used through TI provided API."]
pub type BypbothR = crate::BitReader<Bypboth>;
impl BypbothR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bypboth {
        match self.bits {
            true => Bypboth::En,
            false => Bypboth::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bypboth::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bypboth::Dis
    }
}
#[doc = "Field `BYPBOTH` writer - Internal. Only to be used through TI provided API."]
pub type BypbothW<'a, REG> = crate::BitWriter<'a, REG, Bypboth>;
impl<'a, REG> BypbothW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bypboth::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bypboth::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bypfirst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bypfirst> for bool {
    #[inline(always)]
    fn from(variant: Bypfirst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BYPFIRST` reader - Internal. Only to be used through TI provided API."]
pub type BypfirstR = crate::BitReader<Bypfirst>;
impl BypfirstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bypfirst {
        match self.bits {
            true => Bypfirst::En,
            false => Bypfirst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bypfirst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bypfirst::Dis
    }
}
#[doc = "Field `BYPFIRST` writer - Internal. Only to be used through TI provided API."]
pub type BypfirstW<'a, REG> = crate::BitWriter<'a, REG, Bypfirst>;
impl<'a, REG> BypfirstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bypfirst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bypfirst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdn {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pdn> for bool {
    #[inline(always)]
    fn from(variant: Pdn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PDN` reader - Internal. Only to be used through TI provided API."]
pub type PdnR = crate::BitReader<Pdn>;
impl PdnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pdn {
        match self.bits {
            true => Pdn::En,
            false => Pdn::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pdn::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pdn::Dis
    }
}
#[doc = "Field `PDN` writer - Internal. Only to be used through TI provided API."]
pub type PdnW<'a, REG> = crate::BitWriter<'a, REG, Pdn>;
impl<'a, REG> PdnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pdn::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pdn::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Firsttrim {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Firsttrim> for u8 {
    #[inline(always)]
    fn from(variant: Firsttrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Firsttrim {
    type Ux = u8;
}
impl crate::IsEnum for Firsttrim {}
#[doc = "Field `FIRSTTRIM` reader - Internal. Only to be used through TI provided API."]
pub type FirsttrimR = crate::FieldReader<Firsttrim>;
impl FirsttrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Firsttrim> {
        match self.bits {
            15 => Some(Firsttrim::Ones),
            0 => Some(Firsttrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Firsttrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Firsttrim::Zeros
    }
}
#[doc = "Field `FIRSTTRIM` writer - Internal. Only to be used through TI provided API."]
pub type FirsttrimW<'a, REG> = crate::FieldWriter<'a, REG, 4, Firsttrim>;
impl<'a, REG> FirsttrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Firsttrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Firsttrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Secondtrim {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Ones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Secondtrim> for u8 {
    #[inline(always)]
    fn from(variant: Secondtrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Secondtrim {
    type Ux = u8;
}
impl crate::IsEnum for Secondtrim {}
#[doc = "Field `SECONDTRIM` reader - Internal. Only to be used through TI provided API."]
pub type SecondtrimR = crate::FieldReader<Secondtrim>;
impl SecondtrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Secondtrim> {
        match self.bits {
            63 => Some(Secondtrim::Ones),
            0 => Some(Secondtrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Secondtrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Secondtrim::Zeros
    }
}
#[doc = "Field `SECONDTRIM` writer - Internal. Only to be used through TI provided API."]
pub type SecondtrimW<'a, REG> = crate::FieldWriter<'a, REG, 6, Secondtrim>;
impl<'a, REG> SecondtrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Secondtrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Secondtrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Itst {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Both = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Second = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    First = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Itst> for u8 {
    #[inline(always)]
    fn from(variant: Itst) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Itst {
    type Ux = u8;
}
impl crate::IsEnum for Itst {}
#[doc = "Field `ITST` reader - Internal. Only to be used through TI provided API."]
pub type ItstR = crate::FieldReader<Itst>;
impl ItstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Itst {
        match self.bits {
            3 => Itst::Both,
            2 => Itst::Second,
            1 => Itst::First,
            0 => Itst::Dis,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_both(&self) -> bool {
        *self == Itst::Both
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_second(&self) -> bool {
        *self == Itst::Second
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_first(&self) -> bool {
        *self == Itst::First
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Itst::Dis
    }
}
#[doc = "Field `ITST` writer - Internal. Only to be used through TI provided API."]
pub type ItstW<'a, REG> = crate::FieldWriter<'a, REG, 2, Itst, crate::Safe>;
impl<'a, REG> ItstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn both(self) -> &'a mut crate::W<REG> {
        self.variant(Itst::Both)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn second(self) -> &'a mut crate::W<REG> {
        self.variant(Itst::Second)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn first(self) -> &'a mut crate::W<REG> {
        self.variant(Itst::First)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Itst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Atst {
    #[doc = "32: Internal. Only to be used through TI provided API."]
    Vssana = 32,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    FirstOut = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    LdoOut = 0,
}
impl From<Atst> for u8 {
    #[inline(always)]
    fn from(variant: Atst) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Atst {
    type Ux = u8;
}
impl crate::IsEnum for Atst {}
#[doc = "Field `ATST` reader - Internal. Only to be used through TI provided API."]
pub type AtstR = crate::FieldReader<Atst>;
impl AtstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Atst> {
        match self.bits {
            32 => Some(Atst::Vssana),
            1 => Some(Atst::FirstOut),
            0 => Some(Atst::LdoOut),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vssana(&self) -> bool {
        *self == Atst::Vssana
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_first_out(&self) -> bool {
        *self == Atst::FirstOut
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ldo_out(&self) -> bool {
        *self == Atst::LdoOut
    }
}
#[doc = "Field `ATST` writer - Internal. Only to be used through TI provided API."]
pub type AtstW<'a, REG> = crate::FieldWriter<'a, REG, 6, Atst>;
impl<'a, REG> AtstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vssana(self) -> &'a mut crate::W<REG> {
        self.variant(Atst::Vssana)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn first_out(self) -> &'a mut crate::W<REG> {
        self.variant(Atst::FirstOut)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldo_out(self) -> &'a mut crate::W<REG> {
        self.variant(Atst::LdoOut)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chrgfilt {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Chrgfilt> for bool {
    #[inline(always)]
    fn from(variant: Chrgfilt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CHRGFILT` reader - Internal. Only to be used through TI provided API."]
pub type ChrgfiltR = crate::BitReader<Chrgfilt>;
impl ChrgfiltR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Chrgfilt {
        match self.bits {
            true => Chrgfilt::En,
            false => Chrgfilt::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Chrgfilt::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Chrgfilt::Dis
    }
}
#[doc = "Field `CHRGFILT` writer - Internal. Only to be used through TI provided API."]
pub type ChrgfiltW<'a, REG> = crate::BitWriter<'a, REG, Chrgfilt>;
impl<'a, REG> ChrgfiltW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Chrgfilt::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Chrgfilt::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perfm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Perfm> for bool {
    #[inline(always)]
    fn from(variant: Perfm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PERFM` reader - Internal. Only to be used through TI provided API."]
pub type PerfmR = crate::BitReader<Perfm>;
impl PerfmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Perfm {
        match self.bits {
            true => Perfm::En,
            false => Perfm::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Perfm::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Perfm::Dis
    }
}
#[doc = "Field `PERFM` writer - Internal. Only to be used through TI provided API."]
pub type PerfmW<'a, REG> = crate::BitWriter<'a, REG, Perfm>;
impl<'a, REG> PerfmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Perfm::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Perfm::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Divatst {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Divatst> for u8 {
    #[inline(always)]
    fn from(variant: Divatst) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Divatst {
    type Ux = u8;
}
impl crate::IsEnum for Divatst {}
#[doc = "Field `DIVATST` reader - Internal. Only to be used through TI provided API."]
pub type DivatstR = crate::FieldReader<Divatst>;
impl DivatstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Divatst> {
        match self.bits {
            3 => Some(Divatst::Ones),
            0 => Some(Divatst::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Divatst::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Divatst::Zeros
    }
}
#[doc = "Field `DIVATST` writer - Internal. Only to be used through TI provided API."]
pub type DivatstW<'a, REG> = crate::FieldWriter<'a, REG, 2, Divatst>;
impl<'a, REG> DivatstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Divatst::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Divatst::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refsrc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Baw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Xtal = 0,
}
impl From<Refsrc> for bool {
    #[inline(always)]
    fn from(variant: Refsrc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `REFSRC` reader - Internal. Only to be used through TI provided API."]
pub type RefsrcR = crate::BitReader<Refsrc>;
impl RefsrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Refsrc {
        match self.bits {
            true => Refsrc::Baw,
            false => Refsrc::Xtal,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_baw(&self) -> bool {
        *self == Refsrc::Baw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == Refsrc::Xtal
    }
}
#[doc = "Field `REFSRC` writer - Internal. Only to be used through TI provided API."]
pub type RefsrcW<'a, REG> = crate::BitWriter<'a, REG, Refsrc>;
impl<'a, REG> RefsrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn baw(self) -> &'a mut crate::W<REG> {
        self.variant(Refsrc::Baw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut crate::W<REG> {
        self.variant(Refsrc::Xtal)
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
    pub fn bypboth(&self) -> BypbothR {
        BypbothR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bypfirst(&self) -> BypfirstR {
        BypfirstR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdn(&self) -> PdnR {
        PdnR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn firsttrim(&self) -> FirsttrimR {
        FirsttrimR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn secondtrim(&self) -> SecondtrimR {
        SecondtrimR::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn itst(&self) -> ItstR {
        ItstR::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atst(&self) -> AtstR {
        AtstR::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn chrgfilt(&self) -> ChrgfiltR {
        ChrgfiltR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn perfm(&self) -> PerfmR {
        PerfmR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divatst(&self) -> DivatstR {
        DivatstR::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refsrc(&self) -> RefsrcR {
        RefsrcR::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ctl(&mut self) -> CtlW<Dcoldo1Dcoldo0Spec> {
        CtlW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bypboth(&mut self) -> BypbothW<Dcoldo1Dcoldo0Spec> {
        BypbothW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bypfirst(&mut self) -> BypfirstW<Dcoldo1Dcoldo0Spec> {
        BypfirstW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdn(&mut self) -> PdnW<Dcoldo1Dcoldo0Spec> {
        PdnW::new(self, 3)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn firsttrim(&mut self) -> FirsttrimW<Dcoldo1Dcoldo0Spec> {
        FirsttrimW::new(self, 4)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn secondtrim(&mut self) -> SecondtrimW<Dcoldo1Dcoldo0Spec> {
        SecondtrimW::new(self, 8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn itst(&mut self) -> ItstW<Dcoldo1Dcoldo0Spec> {
        ItstW::new(self, 14)
    }
    #[doc = "Bits 16:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atst(&mut self) -> AtstW<Dcoldo1Dcoldo0Spec> {
        AtstW::new(self, 16)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn chrgfilt(&mut self) -> ChrgfiltW<Dcoldo1Dcoldo0Spec> {
        ChrgfiltW::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn perfm(&mut self) -> PerfmW<Dcoldo1Dcoldo0Spec> {
        PerfmW::new(self, 23)
    }
    #[doc = "Bits 24:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn divatst(&mut self) -> DivatstW<Dcoldo1Dcoldo0Spec> {
        DivatstW::new(self, 24)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn refsrc(&mut self) -> RefsrcW<Dcoldo1Dcoldo0Spec> {
        RefsrcW::new(self, 26)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoldo1_dcoldo0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoldo1_dcoldo0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dcoldo1Dcoldo0Spec;
impl crate::RegisterSpec for Dcoldo1Dcoldo0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcoldo1_dcoldo0::R`](R) reader structure"]
impl crate::Readable for Dcoldo1Dcoldo0Spec {}
#[doc = "`write(|w| ..)` method takes [`dcoldo1_dcoldo0::W`](W) writer structure"]
impl crate::Writable for Dcoldo1Dcoldo0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DCOLDO1_DCOLDO0 to value 0"]
impl crate::Resettable for Dcoldo1Dcoldo0Spec {
    const RESET_VALUE: u32 = 0;
}
