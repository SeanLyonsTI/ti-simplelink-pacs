#[doc = "Register `ISET0` reader"]
pub type R = crate::R<Iset0Spec>;
#[doc = "Register `ISET0` writer"]
pub type W = crate::W<Iset0Spec>;
#[doc = "Set Interrupt for MEMRESx overflow.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ovifg {
    #[doc = "1: Interrupt is pending."]
    Set = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Ovifg> for bool {
    #[inline(always)]
    fn from(variant: Ovifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OVIFG` reader - Set Interrupt for MEMRESx overflow."]
pub type OvifgR = crate::BitReader<Ovifg>;
impl OvifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ovifg {
        match self.bits {
            true => Ovifg::Set,
            false => Ovifg::NoEffect,
        }
    }
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Ovifg::Set
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Ovifg::NoEffect
    }
}
#[doc = "Field `OVIFG` writer - Set Interrupt for MEMRESx overflow."]
pub type OvifgW<'a, REG> = crate::BitWriter<'a, REG, Ovifg>;
impl<'a, REG> OvifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Ovifg::Set)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Ovifg::NoEffect)
    }
}
#[doc = "Set interrupt for sequence conversion timeout overflow.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tovifg {
    #[doc = "1: Interrupt is pending."]
    Set = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Tovifg> for bool {
    #[inline(always)]
    fn from(variant: Tovifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOVIFG` reader - Set interrupt for sequence conversion timeout overflow."]
pub type TovifgR = crate::BitReader<Tovifg>;
impl TovifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tovifg {
        match self.bits {
            true => Tovifg::Set,
            false => Tovifg::NoEffect,
        }
    }
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Tovifg::Set
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Tovifg::NoEffect
    }
}
#[doc = "Field `TOVIFG` writer - Set interrupt for sequence conversion timeout overflow."]
pub type TovifgW<'a, REG> = crate::BitWriter<'a, REG, Tovifg>;
impl<'a, REG> TovifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Tovifg::Set)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Tovifg::NoEffect)
    }
}
#[doc = "Set Interrupt for the MEMRESx result register being higher than the WCHIGHx threshold of the window comparator.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Highifg {
    #[doc = "1: Interrupt is pending."]
    Set = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Highifg> for bool {
    #[inline(always)]
    fn from(variant: Highifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HIGHIFG` reader - Set Interrupt for the MEMRESx result register being higher than the WCHIGHx threshold of the window comparator."]
pub type HighifgR = crate::BitReader<Highifg>;
impl HighifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Highifg {
        match self.bits {
            true => Highifg::Set,
            false => Highifg::NoEffect,
        }
    }
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Highifg::Set
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Highifg::NoEffect
    }
}
#[doc = "Field `HIGHIFG` writer - Set Interrupt for the MEMRESx result register being higher than the WCHIGHx threshold of the window comparator."]
pub type HighifgW<'a, REG> = crate::BitWriter<'a, REG, Highifg>;
impl<'a, REG> HighifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Highifg::Set)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Highifg::NoEffect)
    }
}
#[doc = "Set interrupt for MEMRESx result register being below than the WCLOWx threshold of the window comparator.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lowifg {
    #[doc = "1: Interrupt is pending."]
    Set = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Lowifg> for bool {
    #[inline(always)]
    fn from(variant: Lowifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOWIFG` reader - Set interrupt for MEMRESx result register being below than the WCLOWx threshold of the window comparator."]
pub type LowifgR = crate::BitReader<Lowifg>;
impl LowifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lowifg {
        match self.bits {
            true => Lowifg::Set,
            false => Lowifg::NoEffect,
        }
    }
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Lowifg::Set
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Lowifg::NoEffect
    }
}
#[doc = "Field `LOWIFG` writer - Set interrupt for MEMRESx result register being below than the WCLOWx threshold of the window comparator."]
pub type LowifgW<'a, REG> = crate::BitWriter<'a, REG, Lowifg>;
impl<'a, REG> LowifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Lowifg::Set)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Lowifg::NoEffect)
    }
}
#[doc = "Set INIFG interrupt register.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inifg {
    #[doc = "1: Interrupt is pending."]
    Set = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Inifg> for bool {
    #[inline(always)]
    fn from(variant: Inifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INIFG` reader - Set INIFG interrupt register."]
pub type InifgR = crate::BitReader<Inifg>;
impl InifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Inifg {
        match self.bits {
            true => Inifg::Set,
            false => Inifg::NoEffect,
        }
    }
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Inifg::Set
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Inifg::NoEffect
    }
}
#[doc = "Field `INIFG` writer - Set INIFG interrupt register."]
pub type InifgW<'a, REG> = crate::BitWriter<'a, REG, Inifg>;
impl<'a, REG> InifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Inifg::Set)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Inifg::NoEffect)
    }
}
#[doc = "Set interrupt for DMADONE.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmadone {
    #[doc = "1: Interrupt is pending."]
    Set = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Dmadone> for bool {
    #[inline(always)]
    fn from(variant: Dmadone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMADONE` reader - Set interrupt for DMADONE."]
pub type DmadoneR = crate::BitReader<Dmadone>;
impl DmadoneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dmadone {
        match self.bits {
            true => Dmadone::Set,
            false => Dmadone::NoEffect,
        }
    }
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Dmadone::Set
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Dmadone::NoEffect
    }
}
#[doc = "Field `DMADONE` writer - Set interrupt for DMADONE."]
pub type DmadoneW<'a, REG> = crate::BitWriter<'a, REG, Dmadone>;
impl<'a, REG> DmadoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Dmadone::Set)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Dmadone::NoEffect)
    }
}
#[doc = "Set interrupt for MEMRESx underflow.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uvifg {
    #[doc = "1: Interrupt is pending."]
    Set = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Uvifg> for bool {
    #[inline(always)]
    fn from(variant: Uvifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UVIFG` reader - Set interrupt for MEMRESx underflow."]
pub type UvifgR = crate::BitReader<Uvifg>;
impl UvifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Uvifg {
        match self.bits {
            true => Uvifg::Set,
            false => Uvifg::NoEffect,
        }
    }
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Uvifg::Set
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Uvifg::NoEffect
    }
}
#[doc = "Field `UVIFG` writer - Set interrupt for MEMRESx underflow."]
pub type UvifgW<'a, REG> = crate::BitWriter<'a, REG, Uvifg>;
impl<'a, REG> UvifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Uvifg::Set)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Uvifg::NoEffect)
    }
}
#[doc = "Set interrupt for ASC done.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ascdone {
    #[doc = "1: Interrupt is pending."]
    Set = 1,
    #[doc = "0: Interrupt is not pending."]
    NoEffect = 0,
}
impl From<Ascdone> for bool {
    #[inline(always)]
    fn from(variant: Ascdone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ASCDONE` reader - Set interrupt for ASC done."]
pub type AscdoneR = crate::BitReader<Ascdone>;
impl AscdoneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ascdone {
        match self.bits {
            true => Ascdone::Set,
            false => Ascdone::NoEffect,
        }
    }
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Ascdone::Set
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Ascdone::NoEffect
    }
}
#[doc = "Field `ASCDONE` writer - Set interrupt for ASC done."]
pub type AscdoneW<'a, REG> = crate::BitWriter<'a, REG, Ascdone>;
impl<'a, REG> AscdoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Interrupt is pending."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Ascdone::Set)
    }
    #[doc = "Interrupt is not pending."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Ascdone::NoEffect)
    }
}
#[doc = "Set Interrupt status for MEMRES0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg0 {
    #[doc = "1: A new data is ready to be read."]
    Set = 1,
    #[doc = "0: No new data ready."]
    NoEffect = 0,
}
impl From<Memresifg0> for bool {
    #[inline(always)]
    fn from(variant: Memresifg0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG0` reader - Set Interrupt status for MEMRES0."]
pub type Memresifg0R = crate::BitReader<Memresifg0>;
impl Memresifg0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Memresifg0 {
        match self.bits {
            true => Memresifg0::Set,
            false => Memresifg0::NoEffect,
        }
    }
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Memresifg0::Set
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Memresifg0::NoEffect
    }
}
#[doc = "Field `MEMRESIFG0` writer - Set Interrupt status for MEMRES0."]
pub type Memresifg0W<'a, REG> = crate::BitWriter<'a, REG, Memresifg0>;
impl<'a, REG> Memresifg0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg0::Set)
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg0::NoEffect)
    }
}
#[doc = "Set interrupt status for MEMRES1.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg1 {
    #[doc = "1: A new data is ready to be read."]
    Set = 1,
    #[doc = "0: No new data ready."]
    NoEffect = 0,
}
impl From<Memresifg1> for bool {
    #[inline(always)]
    fn from(variant: Memresifg1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG1` reader - Set interrupt status for MEMRES1."]
pub type Memresifg1R = crate::BitReader<Memresifg1>;
impl Memresifg1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Memresifg1 {
        match self.bits {
            true => Memresifg1::Set,
            false => Memresifg1::NoEffect,
        }
    }
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Memresifg1::Set
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Memresifg1::NoEffect
    }
}
#[doc = "Field `MEMRESIFG1` writer - Set interrupt status for MEMRES1."]
pub type Memresifg1W<'a, REG> = crate::BitWriter<'a, REG, Memresifg1>;
impl<'a, REG> Memresifg1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg1::Set)
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg1::NoEffect)
    }
}
#[doc = "Set interrupt status for MEMRES2.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg2 {
    #[doc = "1: A new data is ready to be read."]
    Set = 1,
    #[doc = "0: No new data ready."]
    NoEffect = 0,
}
impl From<Memresifg2> for bool {
    #[inline(always)]
    fn from(variant: Memresifg2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG2` reader - Set interrupt status for MEMRES2."]
pub type Memresifg2R = crate::BitReader<Memresifg2>;
impl Memresifg2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Memresifg2 {
        match self.bits {
            true => Memresifg2::Set,
            false => Memresifg2::NoEffect,
        }
    }
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Memresifg2::Set
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Memresifg2::NoEffect
    }
}
#[doc = "Field `MEMRESIFG2` writer - Set interrupt status for MEMRES2."]
pub type Memresifg2W<'a, REG> = crate::BitWriter<'a, REG, Memresifg2>;
impl<'a, REG> Memresifg2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg2::Set)
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg2::NoEffect)
    }
}
#[doc = "Set interrupt status for MEMRES3.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg3 {
    #[doc = "1: A new data is ready to be read."]
    Set = 1,
    #[doc = "0: No new data ready."]
    NoEffect = 0,
}
impl From<Memresifg3> for bool {
    #[inline(always)]
    fn from(variant: Memresifg3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG3` reader - Set interrupt status for MEMRES3."]
pub type Memresifg3R = crate::BitReader<Memresifg3>;
impl Memresifg3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Memresifg3 {
        match self.bits {
            true => Memresifg3::Set,
            false => Memresifg3::NoEffect,
        }
    }
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Memresifg3::Set
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn is_no_effect(&self) -> bool {
        *self == Memresifg3::NoEffect
    }
}
#[doc = "Field `MEMRESIFG3` writer - Set interrupt status for MEMRES3."]
pub type Memresifg3W<'a, REG> = crate::BitWriter<'a, REG, Memresifg3>;
impl<'a, REG> Memresifg3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "A new data is ready to be read."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg3::Set)
    }
    #[doc = "No new data ready."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg3::NoEffect)
    }
}
impl R {
    #[doc = "Bit 0 - Set Interrupt for MEMRESx overflow."]
    #[inline(always)]
    pub fn ovifg(&self) -> OvifgR {
        OvifgR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set interrupt for sequence conversion timeout overflow."]
    #[inline(always)]
    pub fn tovifg(&self) -> TovifgR {
        TovifgR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set Interrupt for the MEMRESx result register being higher than the WCHIGHx threshold of the window comparator."]
    #[inline(always)]
    pub fn highifg(&self) -> HighifgR {
        HighifgR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set interrupt for MEMRESx result register being below than the WCLOWx threshold of the window comparator."]
    #[inline(always)]
    pub fn lowifg(&self) -> LowifgR {
        LowifgR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set INIFG interrupt register."]
    #[inline(always)]
    pub fn inifg(&self) -> InifgR {
        InifgR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set interrupt for DMADONE."]
    #[inline(always)]
    pub fn dmadone(&self) -> DmadoneR {
        DmadoneR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set interrupt for MEMRESx underflow."]
    #[inline(always)]
    pub fn uvifg(&self) -> UvifgR {
        UvifgR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set interrupt for ASC done."]
    #[inline(always)]
    pub fn ascdone(&self) -> AscdoneR {
        AscdoneR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set Interrupt status for MEMRES0."]
    #[inline(always)]
    pub fn memresifg0(&self) -> Memresifg0R {
        Memresifg0R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set interrupt status for MEMRES1."]
    #[inline(always)]
    pub fn memresifg1(&self) -> Memresifg1R {
        Memresifg1R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set interrupt status for MEMRES2."]
    #[inline(always)]
    pub fn memresifg2(&self) -> Memresifg2R {
        Memresifg2R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set interrupt status for MEMRES3."]
    #[inline(always)]
    pub fn memresifg3(&self) -> Memresifg3R {
        Memresifg3R::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Set Interrupt for MEMRESx overflow."]
    #[inline(always)]
    #[must_use]
    pub fn ovifg(&mut self) -> OvifgW<Iset0Spec> {
        OvifgW::new(self, 0)
    }
    #[doc = "Bit 1 - Set interrupt for sequence conversion timeout overflow."]
    #[inline(always)]
    #[must_use]
    pub fn tovifg(&mut self) -> TovifgW<Iset0Spec> {
        TovifgW::new(self, 1)
    }
    #[doc = "Bit 2 - Set Interrupt for the MEMRESx result register being higher than the WCHIGHx threshold of the window comparator."]
    #[inline(always)]
    #[must_use]
    pub fn highifg(&mut self) -> HighifgW<Iset0Spec> {
        HighifgW::new(self, 2)
    }
    #[doc = "Bit 3 - Set interrupt for MEMRESx result register being below than the WCLOWx threshold of the window comparator."]
    #[inline(always)]
    #[must_use]
    pub fn lowifg(&mut self) -> LowifgW<Iset0Spec> {
        LowifgW::new(self, 3)
    }
    #[doc = "Bit 4 - Set INIFG interrupt register."]
    #[inline(always)]
    #[must_use]
    pub fn inifg(&mut self) -> InifgW<Iset0Spec> {
        InifgW::new(self, 4)
    }
    #[doc = "Bit 5 - Set interrupt for DMADONE."]
    #[inline(always)]
    #[must_use]
    pub fn dmadone(&mut self) -> DmadoneW<Iset0Spec> {
        DmadoneW::new(self, 5)
    }
    #[doc = "Bit 6 - Set interrupt for MEMRESx underflow."]
    #[inline(always)]
    #[must_use]
    pub fn uvifg(&mut self) -> UvifgW<Iset0Spec> {
        UvifgW::new(self, 6)
    }
    #[doc = "Bit 7 - Set interrupt for ASC done."]
    #[inline(always)]
    #[must_use]
    pub fn ascdone(&mut self) -> AscdoneW<Iset0Spec> {
        AscdoneW::new(self, 7)
    }
    #[doc = "Bit 8 - Set Interrupt status for MEMRES0."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg0(&mut self) -> Memresifg0W<Iset0Spec> {
        Memresifg0W::new(self, 8)
    }
    #[doc = "Bit 9 - Set interrupt status for MEMRES1."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg1(&mut self) -> Memresifg1W<Iset0Spec> {
        Memresifg1W::new(self, 9)
    }
    #[doc = "Bit 10 - Set interrupt status for MEMRES2."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg2(&mut self) -> Memresifg2W<Iset0Spec> {
        Memresifg2W::new(self, 10)
    }
    #[doc = "Bit 11 - Set interrupt status for MEMRES3."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg3(&mut self) -> Memresifg3W<Iset0Spec> {
        Memresifg3W::new(self, 11)
    }
}
#[doc = "Interrupt set register. This register can used by software for diagnostics and safety checking purposes. Writing a 1 to a bit in this register will set the event and the corresponding RIS bit also gets set. If the corresponding IMASK bit is set, then the corresponding MIS register bit also gets set.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`iset0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`iset0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Iset0Spec;
impl crate::RegisterSpec for Iset0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`iset0::R`](R) reader structure"]
impl crate::Readable for Iset0Spec {}
#[doc = "`write(|w| ..)` method takes [`iset0::W`](W) writer structure"]
impl crate::Writable for Iset0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ISET0 to value 0"]
impl crate::Resettable for Iset0Spec {
    const RESET_VALUE: u32 = 0;
}
