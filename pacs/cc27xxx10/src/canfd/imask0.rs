#[doc = "Register `IMASK0` reader"]
pub type R = crate::R<Imask0Spec>;
#[doc = "Register `IMASK0` writer"]
pub type W = crate::W<Imask0Spec>;
#[doc = "MCAN Interrupt Line 0 mask for MIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intl0 {
    #[doc = "1: Set Interrrupt Mask"]
    Set = 1,
    #[doc = "0: Clear Interrupt Mask"]
    Clr = 0,
}
impl From<Intl0> for bool {
    #[inline(always)]
    fn from(variant: Intl0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INTL0` reader - MCAN Interrupt Line 0 mask for MIS0."]
pub type Intl0R = crate::BitReader<Intl0>;
impl Intl0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Intl0 {
        match self.bits {
            true => Intl0::Set,
            false => Intl0::Clr,
        }
    }
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Intl0::Set
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Intl0::Clr
    }
}
#[doc = "Field `INTL0` writer - MCAN Interrupt Line 0 mask for MIS0."]
pub type Intl0W<'a, REG> = crate::BitWriter<'a, REG, Intl0>;
impl<'a, REG> Intl0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Intl0::Set)
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Intl0::Clr)
    }
}
#[doc = "MCAN Interrupt Line1 mask for MIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intl1 {
    #[doc = "1: Set Interrrupt Mask"]
    Set = 1,
    #[doc = "0: Clear Interrupt Mask"]
    Clr = 0,
}
impl From<Intl1> for bool {
    #[inline(always)]
    fn from(variant: Intl1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INTL1` reader - MCAN Interrupt Line1 mask for MIS0."]
pub type Intl1R = crate::BitReader<Intl1>;
impl Intl1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Intl1 {
        match self.bits {
            true => Intl1::Set,
            false => Intl1::Clr,
        }
    }
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Intl1::Set
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Intl1::Clr
    }
}
#[doc = "Field `INTL1` writer - MCAN Interrupt Line1 mask for MIS0."]
pub type Intl1W<'a, REG> = crate::BitWriter<'a, REG, Intl1>;
impl<'a, REG> Intl1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Intl1::Set)
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Intl1::Clr)
    }
}
#[doc = "Message RAM SEC interrupt mask for MIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sec {
    #[doc = "1: Set Interrrupt Mask"]
    Set = 1,
    #[doc = "0: Clear Interrupt Mask"]
    Clr = 0,
}
impl From<Sec> for bool {
    #[inline(always)]
    fn from(variant: Sec) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEC` reader - Message RAM SEC interrupt mask for MIS0."]
pub type SecR = crate::BitReader<Sec>;
impl SecR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sec {
        match self.bits {
            true => Sec::Set,
            false => Sec::Clr,
        }
    }
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Sec::Set
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Sec::Clr
    }
}
#[doc = "Field `SEC` writer - Message RAM SEC interrupt mask for MIS0."]
pub type SecW<'a, REG> = crate::BitWriter<'a, REG, Sec>;
impl<'a, REG> SecW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Sec::Set)
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Sec::Clr)
    }
}
#[doc = "Message RAM DED interrupt mask for MIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ded {
    #[doc = "1: Set Interrrupt Mask"]
    Set = 1,
    #[doc = "0: Clear Interrupt Mask"]
    Clr = 0,
}
impl From<Ded> for bool {
    #[inline(always)]
    fn from(variant: Ded) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DED` reader - Message RAM DED interrupt mask for MIS0."]
pub type DedR = crate::BitReader<Ded>;
impl DedR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ded {
        match self.bits {
            true => Ded::Set,
            false => Ded::Clr,
        }
    }
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Ded::Set
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Ded::Clr
    }
}
#[doc = "Field `DED` writer - Message RAM DED interrupt mask for MIS0."]
pub type DedW<'a, REG> = crate::BitWriter<'a, REG, Ded>;
impl<'a, REG> DedW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Ded::Set)
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Ded::Clr)
    }
}
#[doc = "External Timestamp Counter Overflow interrupt mask for MIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtTsOrWake {
    #[doc = "1: Set Interrrupt Mask"]
    Set = 1,
    #[doc = "0: Clear Interrupt Mask"]
    Clr = 0,
}
impl From<ExtTsOrWake> for bool {
    #[inline(always)]
    fn from(variant: ExtTsOrWake) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EXT_TS_OR_WAKE` reader - External Timestamp Counter Overflow interrupt mask for MIS0."]
pub type ExtTsOrWakeR = crate::BitReader<ExtTsOrWake>;
impl ExtTsOrWakeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ExtTsOrWake {
        match self.bits {
            true => ExtTsOrWake::Set,
            false => ExtTsOrWake::Clr,
        }
    }
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == ExtTsOrWake::Set
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == ExtTsOrWake::Clr
    }
}
#[doc = "Field `EXT_TS_OR_WAKE` writer - External Timestamp Counter Overflow interrupt mask for MIS0."]
pub type ExtTsOrWakeW<'a, REG> = crate::BitWriter<'a, REG, ExtTsOrWake>;
impl<'a, REG> ExtTsOrWakeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(ExtTsOrWake::Set)
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(ExtTsOrWake::Clr)
    }
}
#[doc = "Filter event 2 interrupt mask for MIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fe2 {
    #[doc = "1: Set Interrrupt Mask"]
    Set = 1,
    #[doc = "0: Clear Interrupt Mask"]
    Clr = 0,
}
impl From<Fe2> for bool {
    #[inline(always)]
    fn from(variant: Fe2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FE2` reader - Filter event 2 interrupt mask for MIS0."]
pub type Fe2R = crate::BitReader<Fe2>;
impl Fe2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fe2 {
        match self.bits {
            true => Fe2::Set,
            false => Fe2::Clr,
        }
    }
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Fe2::Set
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Fe2::Clr
    }
}
#[doc = "Field `FE2` writer - Filter event 2 interrupt mask for MIS0."]
pub type Fe2W<'a, REG> = crate::BitWriter<'a, REG, Fe2>;
impl<'a, REG> Fe2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Fe2::Set)
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Fe2::Clr)
    }
}
#[doc = "DMA DONE channel 0 interrupt mask for MIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaDone0 {
    #[doc = "1: Set Interrrupt Mask"]
    Set = 1,
    #[doc = "0: Clear Interrupt Mask"]
    Clr = 0,
}
impl From<DmaDone0> for bool {
    #[inline(always)]
    fn from(variant: DmaDone0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA_DONE0` reader - DMA DONE channel 0 interrupt mask for MIS0."]
pub type DmaDone0R = crate::BitReader<DmaDone0>;
impl DmaDone0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DmaDone0 {
        match self.bits {
            true => DmaDone0::Set,
            false => DmaDone0::Clr,
        }
    }
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == DmaDone0::Set
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == DmaDone0::Clr
    }
}
#[doc = "Field `DMA_DONE0` writer - DMA DONE channel 0 interrupt mask for MIS0."]
pub type DmaDone0W<'a, REG> = crate::BitWriter<'a, REG, DmaDone0>;
impl<'a, REG> DmaDone0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone0::Set)
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone0::Clr)
    }
}
#[doc = "DMA DONE channel 1 interrupt mask for MIS0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaDone1 {
    #[doc = "1: Set Interrrupt Mask"]
    Set = 1,
    #[doc = "0: Clear Interrupt Mask"]
    Clr = 0,
}
impl From<DmaDone1> for bool {
    #[inline(always)]
    fn from(variant: DmaDone1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMA_DONE1` reader - DMA DONE channel 1 interrupt mask for MIS0."]
pub type DmaDone1R = crate::BitReader<DmaDone1>;
impl DmaDone1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DmaDone1 {
        match self.bits {
            true => DmaDone1::Set,
            false => DmaDone1::Clr,
        }
    }
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == DmaDone1::Set
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == DmaDone1::Clr
    }
}
#[doc = "Field `DMA_DONE1` writer - DMA DONE channel 1 interrupt mask for MIS0."]
pub type DmaDone1W<'a, REG> = crate::BitWriter<'a, REG, DmaDone1>;
impl<'a, REG> DmaDone1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Set Interrrupt Mask"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone1::Set)
    }
    #[doc = "Clear Interrupt Mask"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(DmaDone1::Clr)
    }
}
impl R {
    #[doc = "Bit 0 - MCAN Interrupt Line 0 mask for MIS0."]
    #[inline(always)]
    pub fn intl0(&self) -> Intl0R {
        Intl0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - MCAN Interrupt Line1 mask for MIS0."]
    #[inline(always)]
    pub fn intl1(&self) -> Intl1R {
        Intl1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Message RAM SEC interrupt mask for MIS0."]
    #[inline(always)]
    pub fn sec(&self) -> SecR {
        SecR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Message RAM DED interrupt mask for MIS0."]
    #[inline(always)]
    pub fn ded(&self) -> DedR {
        DedR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - External Timestamp Counter Overflow interrupt mask for MIS0."]
    #[inline(always)]
    pub fn ext_ts_or_wake(&self) -> ExtTsOrWakeR {
        ExtTsOrWakeR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Filter event 2 interrupt mask for MIS0."]
    #[inline(always)]
    pub fn fe2(&self) -> Fe2R {
        Fe2R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - DMA DONE channel 0 interrupt mask for MIS0."]
    #[inline(always)]
    pub fn dma_done0(&self) -> DmaDone0R {
        DmaDone0R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - DMA DONE channel 1 interrupt mask for MIS0."]
    #[inline(always)]
    pub fn dma_done1(&self) -> DmaDone1R {
        DmaDone1R::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - MCAN Interrupt Line 0 mask for MIS0."]
    #[inline(always)]
    #[must_use]
    pub fn intl0(&mut self) -> Intl0W<Imask0Spec> {
        Intl0W::new(self, 0)
    }
    #[doc = "Bit 1 - MCAN Interrupt Line1 mask for MIS0."]
    #[inline(always)]
    #[must_use]
    pub fn intl1(&mut self) -> Intl1W<Imask0Spec> {
        Intl1W::new(self, 1)
    }
    #[doc = "Bit 2 - Message RAM SEC interrupt mask for MIS0."]
    #[inline(always)]
    #[must_use]
    pub fn sec(&mut self) -> SecW<Imask0Spec> {
        SecW::new(self, 2)
    }
    #[doc = "Bit 3 - Message RAM DED interrupt mask for MIS0."]
    #[inline(always)]
    #[must_use]
    pub fn ded(&mut self) -> DedW<Imask0Spec> {
        DedW::new(self, 3)
    }
    #[doc = "Bit 4 - External Timestamp Counter Overflow interrupt mask for MIS0."]
    #[inline(always)]
    #[must_use]
    pub fn ext_ts_or_wake(&mut self) -> ExtTsOrWakeW<Imask0Spec> {
        ExtTsOrWakeW::new(self, 4)
    }
    #[doc = "Bit 5 - Filter event 2 interrupt mask for MIS0."]
    #[inline(always)]
    #[must_use]
    pub fn fe2(&mut self) -> Fe2W<Imask0Spec> {
        Fe2W::new(self, 5)
    }
    #[doc = "Bit 6 - DMA DONE channel 0 interrupt mask for MIS0."]
    #[inline(always)]
    #[must_use]
    pub fn dma_done0(&mut self) -> DmaDone0W<Imask0Spec> {
        DmaDone0W::new(self, 6)
    }
    #[doc = "Bit 7 - DMA DONE channel 1 interrupt mask for MIS0."]
    #[inline(always)]
    #[must_use]
    pub fn dma_done1(&mut self) -> DmaDone1W<Imask0Spec> {
        DmaDone1W::new(self, 7)
    }
}
#[doc = "Interrupt Mask. If a bit is set, then corresponding interrupt is un-masked. Un-masking the interrupt causes the raw interrupt to be visible in IIDX, as well as MIS.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`imask0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imask0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Imask0Spec;
impl crate::RegisterSpec for Imask0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`imask0::R`](R) reader structure"]
impl crate::Readable for Imask0Spec {}
#[doc = "`write(|w| ..)` method takes [`imask0::W`](W) writer structure"]
impl crate::Writable for Imask0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IMASK0 to value 0"]
impl crate::Resettable for Imask0Spec {
    const RESET_VALUE: u32 = 0;
}
