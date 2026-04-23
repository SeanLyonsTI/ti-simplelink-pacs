#[doc = "Register `STA` reader"]
pub type R = crate::R<StaSpec>;
#[doc = "Register `STA` writer"]
pub type W = crate::W<StaSpec>;
#[doc = "Transmit FIFO empty status.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tfe {
    #[doc = "1: Transmit FIFO is empty."]
    Empty = 1,
    #[doc = "0: Transmit FIFO is not empty."]
    NotEmpty = 0,
}
impl From<Tfe> for bool {
    #[inline(always)]
    fn from(variant: Tfe) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TFE` reader - Transmit FIFO empty status."]
pub type TfeR = crate::BitReader<Tfe>;
impl TfeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tfe {
        match self.bits {
            true => Tfe::Empty,
            false => Tfe::NotEmpty,
        }
    }
    #[doc = "Transmit FIFO is empty."]
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        *self == Tfe::Empty
    }
    #[doc = "Transmit FIFO is not empty."]
    #[inline(always)]
    pub fn is_not_empty(&self) -> bool {
        *self == Tfe::NotEmpty
    }
}
#[doc = "Transmit FIFO not full status.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tnf {
    #[doc = "1: Transmit FIFO is not full."]
    NotFull = 1,
    #[doc = "0: Transmit FIFO is full."]
    Full = 0,
}
impl From<Tnf> for bool {
    #[inline(always)]
    fn from(variant: Tnf) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TNF` reader - Transmit FIFO not full status."]
pub type TnfR = crate::BitReader<Tnf>;
impl TnfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tnf {
        match self.bits {
            true => Tnf::NotFull,
            false => Tnf::Full,
        }
    }
    #[doc = "Transmit FIFO is not full."]
    #[inline(always)]
    pub fn is_not_full(&self) -> bool {
        *self == Tnf::NotFull
    }
    #[doc = "Transmit FIFO is full."]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == Tnf::Full
    }
}
#[doc = "Receive FIFO empty status.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfe {
    #[doc = "1: Receive FIFO is empty."]
    Empty = 1,
    #[doc = "0: Receive FIFO is not empty."]
    NotEmpty = 0,
}
impl From<Rfe> for bool {
    #[inline(always)]
    fn from(variant: Rfe) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFE` reader - Receive FIFO empty status."]
pub type RfeR = crate::BitReader<Rfe>;
impl RfeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rfe {
        match self.bits {
            true => Rfe::Empty,
            false => Rfe::NotEmpty,
        }
    }
    #[doc = "Receive FIFO is empty."]
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        *self == Rfe::Empty
    }
    #[doc = "Receive FIFO is not empty."]
    #[inline(always)]
    pub fn is_not_empty(&self) -> bool {
        *self == Rfe::NotEmpty
    }
}
#[doc = "Receive FIFO not full status.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rnf {
    #[doc = "1: Receive FIFO is not full."]
    NotFull = 1,
    #[doc = "0: Receive FIFO is full."]
    Full = 0,
}
impl From<Rnf> for bool {
    #[inline(always)]
    fn from(variant: Rnf) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RNF` reader - Receive FIFO not full status."]
pub type RnfR = crate::BitReader<Rnf>;
impl RnfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rnf {
        match self.bits {
            true => Rnf::NotFull,
            false => Rnf::Full,
        }
    }
    #[doc = "Receive FIFO is not full."]
    #[inline(always)]
    pub fn is_not_full(&self) -> bool {
        *self == Rnf::NotFull
    }
    #[doc = "Receive FIFO is full."]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == Rnf::Full
    }
}
#[doc = "SPI Busy status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    #[doc = "1: SPI is currently transmitting and/or receiving data, or transmit FIFO is not empty."]
    Active = 1,
    #[doc = "0: SPI is in idle mode."]
    Idle = 0,
}
impl From<Busy> for bool {
    #[inline(always)]
    fn from(variant: Busy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSY` reader - SPI Busy status"]
pub type BusyR = crate::BitReader<Busy>;
impl BusyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Busy {
        match self.bits {
            true => Busy::Active,
            false => Busy::Idle,
        }
    }
    #[doc = "SPI is currently transmitting and/or receiving data, or transmit FIFO is not empty."]
    #[inline(always)]
    pub fn is_active(&self) -> bool {
        *self == Busy::Active
    }
    #[doc = "SPI is in idle mode."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == Busy::Idle
    }
}
#[doc = "Detection of CS deassertion in the middle of a data frame transmission results in this error being set. This feature is only available in the peripheral mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Csd {
    #[doc = "1: An error is generated when CS posedge (deassertion) is detected before the entire data frame is transmitted."]
    Err = 1,
    #[doc = "0: No CS posedge is detected before the entire data frame has been transmitted."]
    Noerr = 0,
}
impl From<Csd> for bool {
    #[inline(always)]
    fn from(variant: Csd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CSD` reader - Detection of CS deassertion in the middle of a data frame transmission results in this error being set. This feature is only available in the peripheral mode."]
pub type CsdR = crate::BitReader<Csd>;
impl CsdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Csd {
        match self.bits {
            true => Csd::Err,
            false => Csd::Noerr,
        }
    }
    #[doc = "An error is generated when CS posedge (deassertion) is detected before the entire data frame is transmitted."]
    #[inline(always)]
    pub fn is_err(&self) -> bool {
        *self == Csd::Err
    }
    #[doc = "No CS posedge is detected before the entire data frame has been transmitted."]
    #[inline(always)]
    pub fn is_noerr(&self) -> bool {
        *self == Csd::Noerr
    }
}
#[doc = "Field `CSD` writer - Detection of CS deassertion in the middle of a data frame transmission results in this error being set. This feature is only available in the peripheral mode."]
pub type CsdW<'a, REG> = crate::BitWriter<'a, REG, Csd>;
impl<'a, REG> CsdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "An error is generated when CS posedge (deassertion) is detected before the entire data frame is transmitted."]
    #[inline(always)]
    pub fn err(self) -> &'a mut crate::W<REG> {
        self.variant(Csd::Err)
    }
    #[doc = "No CS posedge is detected before the entire data frame has been transmitted."]
    #[inline(always)]
    pub fn noerr(self) -> &'a mut crate::W<REG> {
        self.variant(Csd::Noerr)
    }
}
#[doc = "Transmit done. Indicates whether the last bit has left the Shift register after a transmission\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txdone {
    #[doc = "1: Last bit has been shifted out, and the transmission is done"]
    TxDone = 1,
    #[doc = "0: Last bit has not yet left the Shift register, and the transmission is ongoing."]
    TxOngoing = 0,
}
impl From<Txdone> for bool {
    #[inline(always)]
    fn from(variant: Txdone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXDONE` reader - Transmit done. Indicates whether the last bit has left the Shift register after a transmission"]
pub type TxdoneR = crate::BitReader<Txdone>;
impl TxdoneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txdone {
        match self.bits {
            true => Txdone::TxDone,
            false => Txdone::TxOngoing,
        }
    }
    #[doc = "Last bit has been shifted out, and the transmission is done"]
    #[inline(always)]
    pub fn is_tx_done(&self) -> bool {
        *self == Txdone::TxDone
    }
    #[doc = "Last bit has not yet left the Shift register, and the transmission is ongoing."]
    #[inline(always)]
    pub fn is_tx_ongoing(&self) -> bool {
        *self == Txdone::TxOngoing
    }
}
#[doc = "Field `TXDONE` writer - Transmit done. Indicates whether the last bit has left the Shift register after a transmission"]
pub type TxdoneW<'a, REG> = crate::BitWriter<'a, REG, Txdone>;
impl<'a, REG> TxdoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Last bit has been shifted out, and the transmission is done"]
    #[inline(always)]
    pub fn tx_done(self) -> &'a mut crate::W<REG> {
        self.variant(Txdone::TxDone)
    }
    #[doc = "Last bit has not yet left the Shift register, and the transmission is ongoing."]
    #[inline(always)]
    pub fn tx_ongoing(self) -> &'a mut crate::W<REG> {
        self.variant(Txdone::TxOngoing)
    }
}
#[doc = "Field `TXFIFOLVL` reader - Indicates how many locations of TXFIFO are currently filled with data"]
pub type TxfifolvlR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - Transmit FIFO empty status."]
    #[inline(always)]
    pub fn tfe(&self) -> TfeR {
        TfeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Transmit FIFO not full status."]
    #[inline(always)]
    pub fn tnf(&self) -> TnfR {
        TnfR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Receive FIFO empty status."]
    #[inline(always)]
    pub fn rfe(&self) -> RfeR {
        RfeR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Receive FIFO not full status."]
    #[inline(always)]
    pub fn rnf(&self) -> RnfR {
        RnfR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - SPI Busy status"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Detection of CS deassertion in the middle of a data frame transmission results in this error being set. This feature is only available in the peripheral mode."]
    #[inline(always)]
    pub fn csd(&self) -> CsdR {
        CsdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Transmit done. Indicates whether the last bit has left the Shift register after a transmission"]
    #[inline(always)]
    pub fn txdone(&self) -> TxdoneR {
        TxdoneR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:13 - Indicates how many locations of TXFIFO are currently filled with data"]
    #[inline(always)]
    pub fn txfifolvl(&self) -> TxfifolvlR {
        TxfifolvlR::new(((self.bits >> 8) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bit 5 - Detection of CS deassertion in the middle of a data frame transmission results in this error being set. This feature is only available in the peripheral mode."]
    #[inline(always)]
    #[must_use]
    pub fn csd(&mut self) -> CsdW<StaSpec> {
        CsdW::new(self, 5)
    }
    #[doc = "Bit 6 - Transmit done. Indicates whether the last bit has left the Shift register after a transmission"]
    #[inline(always)]
    #[must_use]
    pub fn txdone(&mut self) -> TxdoneW<StaSpec> {
        TxdoneW::new(self, 6)
    }
}
#[doc = "Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`sta::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`sta::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StaSpec;
impl crate::RegisterSpec for StaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sta::R`](R) reader structure"]
impl crate::Readable for StaSpec {}
#[doc = "`write(|w| ..)` method takes [`sta::W`](W) writer structure"]
impl crate::Writable for StaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets STA to value 0x0f"]
impl crate::Resettable for StaSpec {
    const RESET_VALUE: u32 = 0x0f;
}
