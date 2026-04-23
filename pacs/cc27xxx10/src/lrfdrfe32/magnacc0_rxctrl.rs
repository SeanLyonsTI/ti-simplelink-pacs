#[doc = "Register `MAGNACC0_RXCTRL` reader"]
pub type R = crate::R<Magnacc0RxctrlSpec>;
#[doc = "Register `MAGNACC0_RXCTRL` writer"]
pub type W = crate::W<Magnacc0RxctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lnagain {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Max = 15,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Min3db = 7,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Min6db = 3,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Min9db = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min12db = 0,
}
impl From<Lnagain> for u8 {
    #[inline(always)]
    fn from(variant: Lnagain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Lnagain {
    type Ux = u8;
}
impl crate::IsEnum for Lnagain {}
#[doc = "Field `LNAGAIN` reader - Internal. Only to be used through TI provided API."]
pub type LnagainR = crate::FieldReader<Lnagain>;
impl LnagainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Lnagain> {
        match self.bits {
            15 => Some(Lnagain::Max),
            7 => Some(Lnagain::Min3db),
            3 => Some(Lnagain::Min6db),
            1 => Some(Lnagain::Min9db),
            0 => Some(Lnagain::Min12db),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Lnagain::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min3db(&self) -> bool {
        *self == Lnagain::Min3db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min6db(&self) -> bool {
        *self == Lnagain::Min6db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min9db(&self) -> bool {
        *self == Lnagain::Min9db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min12db(&self) -> bool {
        *self == Lnagain::Min12db
    }
}
#[doc = "Field `LNAGAIN` writer - Internal. Only to be used through TI provided API."]
pub type LnagainW<'a, REG> = crate::FieldWriter<'a, REG, 4, Lnagain>;
impl<'a, REG> LnagainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Lnagain::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min3db(self) -> &'a mut crate::W<REG> {
        self.variant(Lnagain::Min3db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min6db(self) -> &'a mut crate::W<REG> {
        self.variant(Lnagain::Min6db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min9db(self) -> &'a mut crate::W<REG> {
        self.variant(Lnagain::Min9db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min12db(self) -> &'a mut crate::W<REG> {
        self.variant(Lnagain::Min12db)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ifampgc {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Max = 31,
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Min3db = 15,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Min6db = 7,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Min9db = 3,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Min12db = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min15db = 0,
}
impl From<Ifampgc> for u8 {
    #[inline(always)]
    fn from(variant: Ifampgc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ifampgc {
    type Ux = u8;
}
impl crate::IsEnum for Ifampgc {}
#[doc = "Field `IFAMPGC` reader - Internal. Only to be used through TI provided API."]
pub type IfampgcR = crate::FieldReader<Ifampgc>;
impl IfampgcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ifampgc> {
        match self.bits {
            31 => Some(Ifampgc::Max),
            15 => Some(Ifampgc::Min3db),
            7 => Some(Ifampgc::Min6db),
            3 => Some(Ifampgc::Min9db),
            1 => Some(Ifampgc::Min12db),
            0 => Some(Ifampgc::Min15db),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Ifampgc::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min3db(&self) -> bool {
        *self == Ifampgc::Min3db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min6db(&self) -> bool {
        *self == Ifampgc::Min6db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min9db(&self) -> bool {
        *self == Ifampgc::Min9db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min12db(&self) -> bool {
        *self == Ifampgc::Min12db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min15db(&self) -> bool {
        *self == Ifampgc::Min15db
    }
}
#[doc = "Field `IFAMPGC` writer - Internal. Only to be used through TI provided API."]
pub type IfampgcW<'a, REG> = crate::FieldWriter<'a, REG, 5, Ifampgc>;
impl<'a, REG> IfampgcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Ifampgc::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min3db(self) -> &'a mut crate::W<REG> {
        self.variant(Ifampgc::Min3db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min6db(self) -> &'a mut crate::W<REG> {
        self.variant(Ifampgc::Min6db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min9db(self) -> &'a mut crate::W<REG> {
        self.variant(Ifampgc::Min9db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min12db(self) -> &'a mut crate::W<REG> {
        self.variant(Ifampgc::Min12db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min15db(self) -> &'a mut crate::W<REG> {
        self.variant(Ifampgc::Min15db)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Attn {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    _21db = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    _18db = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    _15db = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    _12db = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    _9db = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    _6db = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    _3db = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Noatt = 0,
}
impl From<Attn> for u8 {
    #[inline(always)]
    fn from(variant: Attn) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Attn {
    type Ux = u8;
}
impl crate::IsEnum for Attn {}
#[doc = "Field `ATTN` reader - Internal. Only to be used through TI provided API."]
pub type AttnR = crate::FieldReader<Attn>;
impl AttnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Attn {
        match self.bits {
            7 => Attn::_21db,
            6 => Attn::_18db,
            5 => Attn::_15db,
            4 => Attn::_12db,
            3 => Attn::_9db,
            2 => Attn::_6db,
            1 => Attn::_3db,
            0 => Attn::Noatt,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_21db(&self) -> bool {
        *self == Attn::_21db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_18db(&self) -> bool {
        *self == Attn::_18db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_15db(&self) -> bool {
        *self == Attn::_15db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_12db(&self) -> bool {
        *self == Attn::_12db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_9db(&self) -> bool {
        *self == Attn::_9db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_6db(&self) -> bool {
        *self == Attn::_6db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_3db(&self) -> bool {
        *self == Attn::_3db
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_noatt(&self) -> bool {
        *self == Attn::Noatt
    }
}
#[doc = "Field `ATTN` writer - Internal. Only to be used through TI provided API."]
pub type AttnW<'a, REG> = crate::FieldWriter<'a, REG, 3, Attn, crate::Safe>;
impl<'a, REG> AttnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _21db(self) -> &'a mut crate::W<REG> {
        self.variant(Attn::_21db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _18db(self) -> &'a mut crate::W<REG> {
        self.variant(Attn::_18db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _15db(self) -> &'a mut crate::W<REG> {
        self.variant(Attn::_15db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _12db(self) -> &'a mut crate::W<REG> {
        self.variant(Attn::_12db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _9db(self) -> &'a mut crate::W<REG> {
        self.variant(Attn::_9db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _6db(self) -> &'a mut crate::W<REG> {
        self.variant(Attn::_6db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _3db(self) -> &'a mut crate::W<REG> {
        self.variant(Attn::_3db)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn noatt(self) -> &'a mut crate::W<REG> {
        self.variant(Attn::Noatt)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spare {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Spare> for bool {
    #[inline(always)]
    fn from(variant: Spare) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPARE` reader - Internal. Only to be used through TI provided API."]
pub type SpareR = crate::BitReader<Spare>;
impl SpareR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spare {
        match self.bits {
            true => Spare::One,
            false => Spare::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Spare::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Spare::Zero
    }
}
#[doc = "Field `SPARE` writer - Internal. Only to be used through TI provided API."]
pub type SpareW<'a, REG> = crate::BitWriter<'a, REG, Spare>;
impl<'a, REG> SpareW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Spare::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Spare::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Val> for u16 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u16;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            65535 => Some(Val::Allones),
            0 => Some(Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Val::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lnagain(&self) -> LnagainR {
        LnagainR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifampgc(&self) -> IfampgcR {
        IfampgcR::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bits 9:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn attn(&self) -> AttnR {
        AttnR::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare(&self) -> SpareR {
        SpareR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lnagain(&mut self) -> LnagainW<Magnacc0RxctrlSpec> {
        LnagainW::new(self, 0)
    }
    #[doc = "Bits 4:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifampgc(&mut self) -> IfampgcW<Magnacc0RxctrlSpec> {
        IfampgcW::new(self, 4)
    }
    #[doc = "Bits 9:11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn attn(&mut self) -> AttnW<Magnacc0RxctrlSpec> {
        AttnW::new(self, 9)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare(&mut self) -> SpareW<Magnacc0RxctrlSpec> {
        SpareW::new(self, 12)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`magnacc0_rxctrl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`magnacc0_rxctrl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Magnacc0RxctrlSpec;
impl crate::RegisterSpec for Magnacc0RxctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`magnacc0_rxctrl::R`](R) reader structure"]
impl crate::Readable for Magnacc0RxctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`magnacc0_rxctrl::W`](W) writer structure"]
impl crate::Writable for Magnacc0RxctrlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MAGNACC0_RXCTRL to value 0"]
impl crate::Resettable for Magnacc0RxctrlSpec {
    const RESET_VALUE: u32 = 0;
}
