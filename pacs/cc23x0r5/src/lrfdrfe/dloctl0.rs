#[doc = "Register `DLOCTL0` reader"]
pub type R = crate::R<Dloctl0Spec>;
#[doc = "Register `DLOCTL0` writer"]
pub type W = crate::W<Dloctl0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rstn {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Active = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Reset = 0,
}
impl From<Rstn> for bool {
    #[inline(always)]
    fn from(variant: Rstn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RSTN` reader - Internal. Only to be used through TI provided API."]
pub type RstnR = crate::BitReader<Rstn>;
impl RstnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rstn {
        match self.bits {
            true => Rstn::Active,
            false => Rstn::Reset,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_active(&self) -> bool {
        *self == Rstn::Active
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reset(&self) -> bool {
        *self == Rstn::Reset
    }
}
#[doc = "Field `RSTN` writer - Internal. Only to be used through TI provided API."]
pub type RstnW<'a, REG> = crate::BitWriter<'a, REG, Rstn>;
impl<'a, REG> RstnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn active(self) -> &'a mut crate::W<REG> {
        self.variant(Rstn::Active)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Rstn::Reset)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loopmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Open = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Closed = 0,
}
impl From<Loopmode> for bool {
    #[inline(always)]
    fn from(variant: Loopmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOOPMODE` reader - Internal. Only to be used through TI provided API."]
pub type LoopmodeR = crate::BitReader<Loopmode>;
impl LoopmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Loopmode {
        match self.bits {
            true => Loopmode::Open,
            false => Loopmode::Closed,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_open(&self) -> bool {
        *self == Loopmode::Open
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_closed(&self) -> bool {
        *self == Loopmode::Closed
    }
}
#[doc = "Field `LOOPMODE` writer - Internal. Only to be used through TI provided API."]
pub type LoopmodeW<'a, REG> = crate::BitWriter<'a, REG, Loopmode>;
impl<'a, REG> LoopmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn open(self) -> &'a mut crate::W<REG> {
        self.variant(Loopmode::Open)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn closed(self) -> &'a mut crate::W<REG> {
        self.variant(Loopmode::Closed)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ph2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Start = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Halt = 0,
}
impl From<Ph2> for bool {
    #[inline(always)]
    fn from(variant: Ph2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PH2` reader - Internal. Only to be used through TI provided API."]
pub type Ph2R = crate::BitReader<Ph2>;
impl Ph2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ph2 {
        match self.bits {
            true => Ph2::Start,
            false => Ph2::Halt,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_start(&self) -> bool {
        *self == Ph2::Start
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_halt(&self) -> bool {
        *self == Ph2::Halt
    }
}
#[doc = "Field `PH2` writer - Internal. Only to be used through TI provided API."]
pub type Ph2W<'a, REG> = crate::BitWriter<'a, REG, Ph2>;
impl<'a, REG> Ph2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn start(self) -> &'a mut crate::W<REG> {
        self.variant(Ph2::Start)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn halt(self) -> &'a mut crate::W<REG> {
        self.variant(Ph2::Halt)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ph3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Start = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Halt = 0,
}
impl From<Ph3> for bool {
    #[inline(always)]
    fn from(variant: Ph3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PH3` reader - Internal. Only to be used through TI provided API."]
pub type Ph3R = crate::BitReader<Ph3>;
impl Ph3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ph3 {
        match self.bits {
            true => Ph3::Start,
            false => Ph3::Halt,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_start(&self) -> bool {
        *self == Ph3::Start
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_halt(&self) -> bool {
        *self == Ph3::Halt
    }
}
#[doc = "Field `PH3` writer - Internal. Only to be used through TI provided API."]
pub type Ph3W<'a, REG> = crate::BitWriter<'a, REG, Ph3>;
impl<'a, REG> Ph3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn start(self) -> &'a mut crate::W<REG> {
        self.variant(Ph3::Start)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn halt(self) -> &'a mut crate::W<REG> {
        self.variant(Ph3::Halt)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Loopupd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Alt = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Def = 0,
}
impl From<Loopupd> for u8 {
    #[inline(always)]
    fn from(variant: Loopupd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Loopupd {
    type Ux = u8;
}
impl crate::IsEnum for Loopupd {}
#[doc = "Field `LOOPUPD` reader - Internal. Only to be used through TI provided API."]
pub type LoopupdR = crate::FieldReader<Loopupd>;
impl LoopupdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Loopupd> {
        match self.bits {
            1 => Some(Loopupd::Alt),
            0 => Some(Loopupd::Def),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_alt(&self) -> bool {
        *self == Loopupd::Alt
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_def(&self) -> bool {
        *self == Loopupd::Def
    }
}
#[doc = "Field `LOOPUPD` writer - Internal. Only to be used through TI provided API."]
pub type LoopupdW<'a, REG> = crate::FieldWriter<'a, REG, 3, Loopupd>;
impl<'a, REG> LoopupdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alt(self) -> &'a mut crate::W<REG> {
        self.variant(Loopupd::Alt)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn def(self) -> &'a mut crate::W<REG> {
        self.variant(Loopupd::Def)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dtstxtal {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Dtstxtal> for bool {
    #[inline(always)]
    fn from(variant: Dtstxtal) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DTSTXTAL` reader - Internal. Only to be used through TI provided API."]
pub type DtstxtalR = crate::BitReader<Dtstxtal>;
impl DtstxtalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dtstxtal {
        match self.bits {
            true => Dtstxtal::One,
            false => Dtstxtal::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Dtstxtal::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Dtstxtal::Zero
    }
}
#[doc = "Field `DTSTXTAL` writer - Internal. Only to be used through TI provided API."]
pub type DtstxtalW<'a, REG> = crate::BitWriter<'a, REG, Dtstxtal>;
impl<'a, REG> DtstxtalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Dtstxtal::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Dtstxtal::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Tdcstop {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Open = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Closed = 0,
}
impl From<Tdcstop> for u8 {
    #[inline(always)]
    fn from(variant: Tdcstop) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Tdcstop {
    type Ux = u8;
}
impl crate::IsEnum for Tdcstop {}
#[doc = "Field `TDCSTOP` reader - Internal. Only to be used through TI provided API."]
pub type TdcstopR = crate::FieldReader<Tdcstop>;
impl TdcstopR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Tdcstop> {
        match self.bits {
            1 => Some(Tdcstop::Open),
            0 => Some(Tdcstop::Closed),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_open(&self) -> bool {
        *self == Tdcstop::Open
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_closed(&self) -> bool {
        *self == Tdcstop::Closed
    }
}
#[doc = "Field `TDCSTOP` writer - Internal. Only to be used through TI provided API."]
pub type TdcstopW<'a, REG> = crate::FieldWriter<'a, REG, 3, Tdcstop>;
impl<'a, REG> TdcstopW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn open(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcstop::Open)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn closed(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcstop::Closed)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rstn(&self) -> RstnR {
        RstnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn loopmode(&self) -> LoopmodeR {
        LoopmodeR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ph2(&self) -> Ph2R {
        Ph2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ph3(&self) -> Ph3R {
        Ph3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn loopupd(&self) -> LoopupdR {
        LoopupdR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtstxtal(&self) -> DtstxtalR {
        DtstxtalR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcstop(&self) -> TdcstopR {
        TdcstopR::new(((self.bits >> 8) & 7) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rstn(&mut self) -> RstnW<Dloctl0Spec> {
        RstnW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn loopmode(&mut self) -> LoopmodeW<Dloctl0Spec> {
        LoopmodeW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ph2(&mut self) -> Ph2W<Dloctl0Spec> {
        Ph2W::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ph3(&mut self) -> Ph3W<Dloctl0Spec> {
        Ph3W::new(self, 3)
    }
    #[doc = "Bits 4:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn loopupd(&mut self) -> LoopupdW<Dloctl0Spec> {
        LoopupdW::new(self, 4)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dtstxtal(&mut self) -> DtstxtalW<Dloctl0Spec> {
        DtstxtalW::new(self, 7)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcstop(&mut self) -> TdcstopW<Dloctl0Spec> {
        TdcstopW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dloctl0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dloctl0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dloctl0Spec;
impl crate::RegisterSpec for Dloctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dloctl0::R`](R) reader structure"]
impl crate::Readable for Dloctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`dloctl0::W`](W) writer structure"]
impl crate::Writable for Dloctl0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DLOCTL0 to value 0"]
impl crate::Resettable for Dloctl0Spec {
    const RESET_VALUE: u32 = 0;
}
