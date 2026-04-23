#[doc = "Register `EVTMSK2` reader"]
pub type R = crate::R<Evtmsk2Spec>;
#[doc = "Register `EVTMSK2` writer"]
pub type W = crate::W<Evtmsk2Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1beapos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1beapos> for bool {
    #[inline(always)]
    fn from(variant: C1beapos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEAPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1beaposR = crate::BitReader<C1beapos>;
impl C1beaposR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1beapos {
        match self.bits {
            true => C1beapos::En,
            false => C1beapos::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1beapos::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1beapos::Dis
    }
}
#[doc = "Field `C1BEAPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1beaposW<'a, REG> = crate::BitWriter<'a, REG, C1beapos>;
impl<'a, REG> C1beaposW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1beapos::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1beapos::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1beaneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1beaneg> for bool {
    #[inline(always)]
    fn from(variant: C1beaneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEANEG` reader - Internal. Only to be used through TI provided API."]
pub type C1beanegR = crate::BitReader<C1beaneg>;
impl C1beanegR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1beaneg {
        match self.bits {
            true => C1beaneg::En,
            false => C1beaneg::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1beaneg::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1beaneg::Dis
    }
}
#[doc = "Field `C1BEANEG` writer - Internal. Only to be used through TI provided API."]
pub type C1beanegW<'a, REG> = crate::BitWriter<'a, REG, C1beaneg>;
impl<'a, REG> C1beanegW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1beaneg::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1beaneg::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1beaany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1beaany> for bool {
    #[inline(always)]
    fn from(variant: C1beaany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEAANY` reader - Internal. Only to be used through TI provided API."]
pub type C1beaanyR = crate::BitReader<C1beaany>;
impl C1beaanyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1beaany {
        match self.bits {
            true => C1beaany::En,
            false => C1beaany::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1beaany::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1beaany::Dis
    }
}
#[doc = "Field `C1BEAANY` writer - Internal. Only to be used through TI provided API."]
pub type C1beaanyW<'a, REG> = crate::BitWriter<'a, REG, C1beaany>;
impl<'a, REG> C1beaanyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1beaany::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1beaany::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebpos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1bebpos> for bool {
    #[inline(always)]
    fn from(variant: C1bebpos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1bebposR = crate::BitReader<C1bebpos>;
impl C1bebposR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1bebpos {
        match self.bits {
            true => C1bebpos::En,
            false => C1bebpos::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1bebpos::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1bebpos::Dis
    }
}
#[doc = "Field `C1BEBPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1bebposW<'a, REG> = crate::BitWriter<'a, REG, C1bebpos>;
impl<'a, REG> C1bebposW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebpos::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebpos::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1bebneg> for bool {
    #[inline(always)]
    fn from(variant: C1bebneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1bebnegR = crate::BitReader<C1bebneg>;
impl C1bebnegR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1bebneg {
        match self.bits {
            true => C1bebneg::En,
            false => C1bebneg::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1bebneg::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1bebneg::Dis
    }
}
#[doc = "Field `C1BEBNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1bebnegW<'a, REG> = crate::BitWriter<'a, REG, C1bebneg>;
impl<'a, REG> C1bebnegW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebneg::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebneg::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1bebany> for bool {
    #[inline(always)]
    fn from(variant: C1bebany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBANY` reader - Internal. Only to be used through TI provided API."]
pub type C1bebanyR = crate::BitReader<C1bebany>;
impl C1bebanyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1bebany {
        match self.bits {
            true => C1bebany::En,
            false => C1bebany::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1bebany::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1bebany::Dis
    }
}
#[doc = "Field `C1BEBANY` writer - Internal. Only to be used through TI provided API."]
pub type C1bebanyW<'a, REG> = crate::BitWriter<'a, REG, C1bebany>;
impl<'a, REG> C1bebanyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebany::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebany::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becpos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1becpos> for bool {
    #[inline(always)]
    fn from(variant: C1becpos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1becposR = crate::BitReader<C1becpos>;
impl C1becposR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becpos {
        match self.bits {
            true => C1becpos::En,
            false => C1becpos::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1becpos::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1becpos::Dis
    }
}
#[doc = "Field `C1BECPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1becposW<'a, REG> = crate::BitWriter<'a, REG, C1becpos>;
impl<'a, REG> C1becposW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1becpos::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1becpos::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1becneg> for bool {
    #[inline(always)]
    fn from(variant: C1becneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1becnegR = crate::BitReader<C1becneg>;
impl C1becnegR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becneg {
        match self.bits {
            true => C1becneg::En,
            false => C1becneg::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1becneg::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1becneg::Dis
    }
}
#[doc = "Field `C1BECNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1becnegW<'a, REG> = crate::BitWriter<'a, REG, C1becneg>;
impl<'a, REG> C1becnegW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1becneg::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1becneg::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1becany> for bool {
    #[inline(always)]
    fn from(variant: C1becany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECANY` reader - Internal. Only to be used through TI provided API."]
pub type C1becanyR = crate::BitReader<C1becany>;
impl C1becanyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becany {
        match self.bits {
            true => C1becany::En,
            false => C1becany::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1becany::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1becany::Dis
    }
}
#[doc = "Field `C1BECANY` writer - Internal. Only to be used through TI provided API."]
pub type C1becanyW<'a, REG> = crate::BitWriter<'a, REG, C1becany>;
impl<'a, REG> C1becanyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1becany::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1becany::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becmbpos {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1becmbpos> for bool {
    #[inline(always)]
    fn from(variant: C1becmbpos) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECMBPOS` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbposR = crate::BitReader<C1becmbpos>;
impl C1becmbposR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becmbpos {
        match self.bits {
            true => C1becmbpos::En,
            false => C1becmbpos::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1becmbpos::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1becmbpos::Dis
    }
}
#[doc = "Field `C1BECMBPOS` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbposW<'a, REG> = crate::BitWriter<'a, REG, C1becmbpos>;
impl<'a, REG> C1becmbposW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbpos::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbpos::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becmbneg {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1becmbneg> for bool {
    #[inline(always)]
    fn from(variant: C1becmbneg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECMBNEG` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbnegR = crate::BitReader<C1becmbneg>;
impl C1becmbnegR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becmbneg {
        match self.bits {
            true => C1becmbneg::En,
            false => C1becmbneg::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1becmbneg::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1becmbneg::Dis
    }
}
#[doc = "Field `C1BECMBNEG` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbnegW<'a, REG> = crate::BitWriter<'a, REG, C1becmbneg>;
impl<'a, REG> C1becmbnegW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbneg::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbneg::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1becmbany {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1becmbany> for bool {
    #[inline(always)]
    fn from(variant: C1becmbany) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BECMBANY` reader - Internal. Only to be used through TI provided API."]
pub type C1becmbanyR = crate::BitReader<C1becmbany>;
impl C1becmbanyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1becmbany {
        match self.bits {
            true => C1becmbany::En,
            false => C1becmbany::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1becmbany::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1becmbany::Dis
    }
}
#[doc = "Field `C1BECMBANY` writer - Internal. Only to be used through TI provided API."]
pub type C1becmbanyW<'a, REG> = crate::BitWriter<'a, REG, C1becmbany>;
impl<'a, REG> C1becmbanyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbany::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1becmbany::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C1bebloaded {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<C1bebloaded> for bool {
    #[inline(always)]
    fn from(variant: C1bebloaded) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `C1BEBLOADED` reader - Internal. Only to be used through TI provided API."]
pub type C1bebloadedR = crate::BitReader<C1bebloaded>;
impl C1bebloadedR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> C1bebloaded {
        match self.bits {
            true => C1bebloaded::En,
            false => C1bebloaded::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == C1bebloaded::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == C1bebloaded::Dis
    }
}
#[doc = "Field `C1BEBLOADED` writer - Internal. Only to be used through TI provided API."]
pub type C1bebloadedW<'a, REG> = crate::BitWriter<'a, REG, C1bebloaded>;
impl<'a, REG> C1bebloadedW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebloaded::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(C1bebloaded::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Gpi0> for bool {
    #[inline(always)]
    fn from(variant: Gpi0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI0` reader - Internal. Only to be used through TI provided API."]
pub type Gpi0R = crate::BitReader<Gpi0>;
impl Gpi0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi0 {
        match self.bits {
            true => Gpi0::En,
            false => Gpi0::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpi0::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpi0::Dis
    }
}
#[doc = "Field `GPI0` writer - Internal. Only to be used through TI provided API."]
pub type Gpi0W<'a, REG> = crate::BitWriter<'a, REG, Gpi0>;
impl<'a, REG> Gpi0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi0::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi0::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gpi1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Gpi1> for bool {
    #[inline(always)]
    fn from(variant: Gpi1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `GPI1` reader - Internal. Only to be used through TI provided API."]
pub type Gpi1R = crate::BitReader<Gpi1>;
impl Gpi1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Gpi1 {
        match self.bits {
            true => Gpi1::En,
            false => Gpi1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Gpi1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Gpi1::Dis
    }
}
#[doc = "Field `GPI1` writer - Internal. Only to be used through TI provided API."]
pub type Gpi1W<'a, REG> = crate::BitWriter<'a, REG, Gpi1>;
impl<'a, REG> Gpi1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi1::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Gpi1::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beapos(&self) -> C1beaposR {
        C1beaposR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beaneg(&self) -> C1beanegR {
        C1beanegR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1beaany(&self) -> C1beaanyR {
        C1beaanyR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bebpos(&self) -> C1bebposR {
        C1bebposR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bebneg(&self) -> C1bebnegR {
        C1bebnegR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bebany(&self) -> C1bebanyR {
        C1bebanyR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becpos(&self) -> C1becposR {
        C1becposR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becneg(&self) -> C1becnegR {
        C1becnegR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becany(&self) -> C1becanyR {
        C1becanyR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbpos(&self) -> C1becmbposR {
        C1becmbposR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbneg(&self) -> C1becmbnegR {
        C1becmbnegR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1becmbany(&self) -> C1becmbanyR {
        C1becmbanyR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn c1bebloaded(&self) -> C1bebloadedR {
        C1bebloadedR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi0(&self) -> Gpi0R {
        Gpi0R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi1(&self) -> Gpi1R {
        Gpi1R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1beapos(&mut self) -> C1beaposW<Evtmsk2Spec> {
        C1beaposW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1beaneg(&mut self) -> C1beanegW<Evtmsk2Spec> {
        C1beanegW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1beaany(&mut self) -> C1beaanyW<Evtmsk2Spec> {
        C1beaanyW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bebpos(&mut self) -> C1bebposW<Evtmsk2Spec> {
        C1bebposW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bebneg(&mut self) -> C1bebnegW<Evtmsk2Spec> {
        C1bebnegW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bebany(&mut self) -> C1bebanyW<Evtmsk2Spec> {
        C1bebanyW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becpos(&mut self) -> C1becposW<Evtmsk2Spec> {
        C1becposW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becneg(&mut self) -> C1becnegW<Evtmsk2Spec> {
        C1becnegW::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becany(&mut self) -> C1becanyW<Evtmsk2Spec> {
        C1becanyW::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becmbpos(&mut self) -> C1becmbposW<Evtmsk2Spec> {
        C1becmbposW::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becmbneg(&mut self) -> C1becmbnegW<Evtmsk2Spec> {
        C1becmbnegW::new(self, 10)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1becmbany(&mut self) -> C1becmbanyW<Evtmsk2Spec> {
        C1becmbanyW::new(self, 11)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn c1bebloaded(&mut self) -> C1bebloadedW<Evtmsk2Spec> {
        C1bebloadedW::new(self, 12)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi0(&mut self) -> Gpi0W<Evtmsk2Spec> {
        Gpi0W::new(self, 14)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn gpi1(&mut self) -> Gpi1W<Evtmsk2Spec> {
        Gpi1W::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evtmsk2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`evtmsk2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evtmsk2Spec;
impl crate::RegisterSpec for Evtmsk2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evtmsk2::R`](R) reader structure"]
impl crate::Readable for Evtmsk2Spec {}
#[doc = "`write(|w| ..)` method takes [`evtmsk2::W`](W) writer structure"]
impl crate::Writable for Evtmsk2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets EVTMSK2 to value 0"]
impl crate::Resettable for Evtmsk2Spec {
    const RESET_VALUE: u32 = 0;
}
