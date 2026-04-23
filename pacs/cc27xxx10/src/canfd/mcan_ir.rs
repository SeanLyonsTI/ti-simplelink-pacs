#[doc = "Register `MCAN_IR` reader"]
pub type R = crate::R<McanIrSpec>;
#[doc = "Register `MCAN_IR` writer"]
pub type W = crate::W<McanIrSpec>;
#[doc = "Field `RF0N` reader - Rx FIFO 0 New Message 0 No new message written to Rx FIFO 0 1 New message written to Rx FIFO 0"]
pub type Rf0nR = crate::BitReader;
#[doc = "Field `RF0N` writer - Rx FIFO 0 New Message 0 No new message written to Rx FIFO 0 1 New message written to Rx FIFO 0"]
pub type Rf0nW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RF0W` reader - Rx FIFO 0 Watermark Reached 0 Rx FIFO 0 fill level below watermark 1 Rx FIFO 0 fill level reached watermark"]
pub type Rf0wR = crate::BitReader;
#[doc = "Field `RF0W` writer - Rx FIFO 0 Watermark Reached 0 Rx FIFO 0 fill level below watermark 1 Rx FIFO 0 fill level reached watermark"]
pub type Rf0wW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RF0F` reader - Rx FIFO 0 Full 0 Rx FIFO 0 not full 1 Rx FIFO 0 full"]
pub type Rf0fR = crate::BitReader;
#[doc = "Field `RF0F` writer - Rx FIFO 0 Full 0 Rx FIFO 0 not full 1 Rx FIFO 0 full"]
pub type Rf0fW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RF0L` reader - Rx FIFO 0 Message Lost 0 No Rx FIFO 0 message lost 1 Rx FIFO 0 message lost, also set after write attempt to Rx FIFO 0 of size zero"]
pub type Rf0lR = crate::BitReader;
#[doc = "Field `RF0L` writer - Rx FIFO 0 Message Lost 0 No Rx FIFO 0 message lost 1 Rx FIFO 0 message lost, also set after write attempt to Rx FIFO 0 of size zero"]
pub type Rf0lW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RF1N` reader - Rx FIFO 1 New Message 0 No new message written to Rx FIFO 1 1 New message written to Rx FIFO 1"]
pub type Rf1nR = crate::BitReader;
#[doc = "Field `RF1N` writer - Rx FIFO 1 New Message 0 No new message written to Rx FIFO 1 1 New message written to Rx FIFO 1"]
pub type Rf1nW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RF1W` reader - Rx FIFO 1 Watermark Reached 0 Rx FIFO 1 fill level below watermark 1 Rx FIFO 1 fill level reached watermark"]
pub type Rf1wR = crate::BitReader;
#[doc = "Field `RF1W` writer - Rx FIFO 1 Watermark Reached 0 Rx FIFO 1 fill level below watermark 1 Rx FIFO 1 fill level reached watermark"]
pub type Rf1wW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RF1F` reader - Rx FIFO 1 Full 0 Rx FIFO 1 not full 1 Rx FIFO 1 full"]
pub type Rf1fR = crate::BitReader;
#[doc = "Field `RF1F` writer - Rx FIFO 1 Full 0 Rx FIFO 1 not full 1 Rx FIFO 1 full"]
pub type Rf1fW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RF1L` reader - Rx FIFO 1 Message Lost 0 No Rx FIFO 1 message lost 1 Rx FIFO 1 message lost, also set after write attempt to Rx FIFO 1 of size zero"]
pub type Rf1lR = crate::BitReader;
#[doc = "Field `RF1L` writer - Rx FIFO 1 Message Lost 0 No Rx FIFO 1 message lost 1 Rx FIFO 1 message lost, also set after write attempt to Rx FIFO 1 of size zero"]
pub type Rf1lW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HPM` reader - High Priority Message 0 No high priority message received 1 High priority message received"]
pub type HpmR = crate::BitReader;
#[doc = "Field `HPM` writer - High Priority Message 0 No high priority message received 1 High priority message received"]
pub type HpmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TC` reader - Transmission Completed 0 No transmission completed 1 Transmission completed"]
pub type TcR = crate::BitReader;
#[doc = "Field `TC` writer - Transmission Completed 0 No transmission completed 1 Transmission completed"]
pub type TcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TCF` reader - Transmission Cancellation Finished 0 No transmission cancellation finished 1 Transmission cancellation finished"]
pub type TcfR = crate::BitReader;
#[doc = "Field `TCF` writer - Transmission Cancellation Finished 0 No transmission cancellation finished 1 Transmission cancellation finished"]
pub type TcfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TFE` reader - Tx FIFO Empty 0 Tx FIFO non-empty 1 Tx FIFO empty"]
pub type TfeR = crate::BitReader;
#[doc = "Field `TFE` writer - Tx FIFO Empty 0 Tx FIFO non-empty 1 Tx FIFO empty"]
pub type TfeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TEFN` reader - Tx Event FIFO New Entry 0 Tx Event FIFO unchanged 1 Tx Handler wrote Tx Event FIFO element"]
pub type TefnR = crate::BitReader;
#[doc = "Field `TEFN` writer - Tx Event FIFO New Entry 0 Tx Event FIFO unchanged 1 Tx Handler wrote Tx Event FIFO element"]
pub type TefnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TEFW` reader - Tx Event FIFO Watermark Reached 0 Tx Event FIFO fill level below watermark 1 Tx Event FIFO fill level reached watermark"]
pub type TefwR = crate::BitReader;
#[doc = "Field `TEFW` writer - Tx Event FIFO Watermark Reached 0 Tx Event FIFO fill level below watermark 1 Tx Event FIFO fill level reached watermark"]
pub type TefwW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TEFF` reader - Tx Event FIFO Full 0 Tx Event FIFO not full 1 Tx Event FIFO full"]
pub type TeffR = crate::BitReader;
#[doc = "Field `TEFF` writer - Tx Event FIFO Full 0 Tx Event FIFO not full 1 Tx Event FIFO full"]
pub type TeffW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TEFL` reader - Tx Event FIFO Element Lost 0 No Tx Event FIFO element lost 1 Tx Event FIFO element lost, also set after write attempt to Tx Event FIFO of size zero"]
pub type TeflR = crate::BitReader;
#[doc = "Field `TEFL` writer - Tx Event FIFO Element Lost 0 No Tx Event FIFO element lost 1 Tx Event FIFO element lost, also set after write attempt to Tx Event FIFO of size zero"]
pub type TeflW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TSW` reader - Timestamp Wraparound 0 No timestamp counter wrap-around 1 Timestamp counter wrapped around"]
pub type TswR = crate::BitReader;
#[doc = "Field `TSW` writer - Timestamp Wraparound 0 No timestamp counter wrap-around 1 Timestamp counter wrapped around"]
pub type TswW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MRAF` reader - Message RAM Access Failure. The flag is set, when the Rx Handler: - has not completed acceptance filtering or storage of an accepted message until the arbitration field of the following message has been received. In this case acceptance filtering or message storage is aborted and the Rx Handler starts processing of the following message. - was not able to write a message to the Message RAM. In this case message storage is aborted. In both cases the FIFO put index is not updated resp. the New Data flag for a dedicated Rx Buffer is not set, a partly stored message is overwritten when the next message is stored to this location. The flag is also set when the Tx Handler was not able to read a message from the Message RAM in time. In this case message transmission is aborted. In case of a Tx Handler access failure the MCAN is switched into Restricted Operation Mode. To leave Restricted Operation Mode, the Host CPU has to reset CCCR.ASM. 0 No Message RAM access failure occurred 1 Message RAM access failure occurred"]
pub type MrafR = crate::BitReader;
#[doc = "Field `MRAF` writer - Message RAM Access Failure. The flag is set, when the Rx Handler: - has not completed acceptance filtering or storage of an accepted message until the arbitration field of the following message has been received. In this case acceptance filtering or message storage is aborted and the Rx Handler starts processing of the following message. - was not able to write a message to the Message RAM. In this case message storage is aborted. In both cases the FIFO put index is not updated resp. the New Data flag for a dedicated Rx Buffer is not set, a partly stored message is overwritten when the next message is stored to this location. The flag is also set when the Tx Handler was not able to read a message from the Message RAM in time. In this case message transmission is aborted. In case of a Tx Handler access failure the MCAN is switched into Restricted Operation Mode. To leave Restricted Operation Mode, the Host CPU has to reset CCCR.ASM. 0 No Message RAM access failure occurred 1 Message RAM access failure occurred"]
pub type MrafW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TOO` reader - Timeout Occurred 0 No timeout 1 Timeout reached"]
pub type TooR = crate::BitReader;
#[doc = "Field `TOO` writer - Timeout Occurred 0 No timeout 1 Timeout reached"]
pub type TooW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DRX` reader - Message Stored to Dedicated Rx Buffer. The flag is set whenever a received message has been stored into a dedicated Rx Buffer. 0 No Rx Buffer updated 1 At least one received message stored into an Rx Buffer"]
pub type DrxR = crate::BitReader;
#[doc = "Field `DRX` writer - Message Stored to Dedicated Rx Buffer. The flag is set whenever a received message has been stored into a dedicated Rx Buffer. 0 No Rx Buffer updated 1 At least one received message stored into an Rx Buffer"]
pub type DrxW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BEU` reader - Bit Error Uncorrected. Message RAM bit error detected, uncorrected. This bit is set when a double bit error is detected by the ECC aggregator attached to the Message RAM. An uncorrected Message RAM bit error sets CCCR.INIT to '1'. This is done to avoid transmission of corrupted data. 0 No bit error detected when reading from Message RAM 1 Bit error detected, uncorrected (e.g. parity logic)"]
pub type BeuR = crate::BitReader;
#[doc = "Field `BEU` writer - Bit Error Uncorrected. Message RAM bit error detected, uncorrected. This bit is set when a double bit error is detected by the ECC aggregator attached to the Message RAM. An uncorrected Message RAM bit error sets CCCR.INIT to '1'. This is done to avoid transmission of corrupted data. 0 No bit error detected when reading from Message RAM 1 Bit error detected, uncorrected (e.g. parity logic)"]
pub type BeuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ELO` reader - Error Logging Overflow 0 CAN Error Logging Counter did not overflow 1 Overflow of CAN Error Logging Counter occurred"]
pub type EloR = crate::BitReader;
#[doc = "Field `ELO` writer - Error Logging Overflow 0 CAN Error Logging Counter did not overflow 1 Overflow of CAN Error Logging Counter occurred"]
pub type EloW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EP` reader - Error Passive 0 Error_Passive status unchanged 1 Error_Passive status changed"]
pub type EpR = crate::BitReader;
#[doc = "Field `EP` writer - Error Passive 0 Error_Passive status unchanged 1 Error_Passive status changed"]
pub type EpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EW` reader - Warning Status 0 Error_Warning status unchanged 1 Error_Warning status changed"]
pub type EwR = crate::BitReader;
#[doc = "Field `EW` writer - Warning Status 0 Error_Warning status unchanged 1 Error_Warning status changed"]
pub type EwW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BO` reader - Bus_Off Status 0 Bus_Off status unchanged 1 Bus_Off status changed"]
pub type BoR = crate::BitReader;
#[doc = "Field `BO` writer - Bus_Off Status 0 Bus_Off status unchanged 1 Bus_Off status changed"]
pub type BoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDI` reader - Watchdog Interrupt 0 No Message RAM Watchdog event occurred 1 Message RAM Watchdog event due to missing READY"]
pub type WdiR = crate::BitReader;
#[doc = "Field `WDI` writer - Watchdog Interrupt 0 No Message RAM Watchdog event occurred 1 Message RAM Watchdog event due to missing READY"]
pub type WdiW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PEA` reader - Protocol Error in Arbitration Phase (Nominal Bit Time is used) 0 No protocol error in arbitration phase 1 Protocol error in arbitration phase detected (PSR.LEC ? 0,7)"]
pub type PeaR = crate::BitReader;
#[doc = "Field `PEA` writer - Protocol Error in Arbitration Phase (Nominal Bit Time is used) 0 No protocol error in arbitration phase 1 Protocol error in arbitration phase detected (PSR.LEC ? 0,7)"]
pub type PeaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PED` reader - Protocol Error in Data Phase (Data Bit Time is used) 0 No protocol error in data phase 1 Protocol error in data phase detected (PSR.DLEC ? 0,7)"]
pub type PedR = crate::BitReader;
#[doc = "Field `PED` writer - Protocol Error in Data Phase (Data Bit Time is used) 0 No protocol error in data phase 1 Protocol error in data phase detected (PSR.DLEC ? 0,7)"]
pub type PedW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ARA` reader - Access to Reserved Address 0 No access to reserved address occurred 1 Access to reserved address occurred"]
pub type AraR = crate::BitReader;
#[doc = "Field `ARA` writer - Access to Reserved Address 0 No access to reserved address occurred 1 Access to reserved address occurred"]
pub type AraW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Rx FIFO 0 New Message 0 No new message written to Rx FIFO 0 1 New message written to Rx FIFO 0"]
    #[inline(always)]
    pub fn rf0n(&self) -> Rf0nR {
        Rf0nR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Rx FIFO 0 Watermark Reached 0 Rx FIFO 0 fill level below watermark 1 Rx FIFO 0 fill level reached watermark"]
    #[inline(always)]
    pub fn rf0w(&self) -> Rf0wR {
        Rf0wR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Rx FIFO 0 Full 0 Rx FIFO 0 not full 1 Rx FIFO 0 full"]
    #[inline(always)]
    pub fn rf0f(&self) -> Rf0fR {
        Rf0fR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Rx FIFO 0 Message Lost 0 No Rx FIFO 0 message lost 1 Rx FIFO 0 message lost, also set after write attempt to Rx FIFO 0 of size zero"]
    #[inline(always)]
    pub fn rf0l(&self) -> Rf0lR {
        Rf0lR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Rx FIFO 1 New Message 0 No new message written to Rx FIFO 1 1 New message written to Rx FIFO 1"]
    #[inline(always)]
    pub fn rf1n(&self) -> Rf1nR {
        Rf1nR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Rx FIFO 1 Watermark Reached 0 Rx FIFO 1 fill level below watermark 1 Rx FIFO 1 fill level reached watermark"]
    #[inline(always)]
    pub fn rf1w(&self) -> Rf1wR {
        Rf1wR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Rx FIFO 1 Full 0 Rx FIFO 1 not full 1 Rx FIFO 1 full"]
    #[inline(always)]
    pub fn rf1f(&self) -> Rf1fR {
        Rf1fR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Rx FIFO 1 Message Lost 0 No Rx FIFO 1 message lost 1 Rx FIFO 1 message lost, also set after write attempt to Rx FIFO 1 of size zero"]
    #[inline(always)]
    pub fn rf1l(&self) -> Rf1lR {
        Rf1lR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - High Priority Message 0 No high priority message received 1 High priority message received"]
    #[inline(always)]
    pub fn hpm(&self) -> HpmR {
        HpmR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Transmission Completed 0 No transmission completed 1 Transmission completed"]
    #[inline(always)]
    pub fn tc(&self) -> TcR {
        TcR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Transmission Cancellation Finished 0 No transmission cancellation finished 1 Transmission cancellation finished"]
    #[inline(always)]
    pub fn tcf(&self) -> TcfR {
        TcfR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Tx FIFO Empty 0 Tx FIFO non-empty 1 Tx FIFO empty"]
    #[inline(always)]
    pub fn tfe(&self) -> TfeR {
        TfeR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Tx Event FIFO New Entry 0 Tx Event FIFO unchanged 1 Tx Handler wrote Tx Event FIFO element"]
    #[inline(always)]
    pub fn tefn(&self) -> TefnR {
        TefnR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Tx Event FIFO Watermark Reached 0 Tx Event FIFO fill level below watermark 1 Tx Event FIFO fill level reached watermark"]
    #[inline(always)]
    pub fn tefw(&self) -> TefwR {
        TefwR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Tx Event FIFO Full 0 Tx Event FIFO not full 1 Tx Event FIFO full"]
    #[inline(always)]
    pub fn teff(&self) -> TeffR {
        TeffR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Tx Event FIFO Element Lost 0 No Tx Event FIFO element lost 1 Tx Event FIFO element lost, also set after write attempt to Tx Event FIFO of size zero"]
    #[inline(always)]
    pub fn tefl(&self) -> TeflR {
        TeflR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Timestamp Wraparound 0 No timestamp counter wrap-around 1 Timestamp counter wrapped around"]
    #[inline(always)]
    pub fn tsw(&self) -> TswR {
        TswR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Message RAM Access Failure. The flag is set, when the Rx Handler: - has not completed acceptance filtering or storage of an accepted message until the arbitration field of the following message has been received. In this case acceptance filtering or message storage is aborted and the Rx Handler starts processing of the following message. - was not able to write a message to the Message RAM. In this case message storage is aborted. In both cases the FIFO put index is not updated resp. the New Data flag for a dedicated Rx Buffer is not set, a partly stored message is overwritten when the next message is stored to this location. The flag is also set when the Tx Handler was not able to read a message from the Message RAM in time. In this case message transmission is aborted. In case of a Tx Handler access failure the MCAN is switched into Restricted Operation Mode. To leave Restricted Operation Mode, the Host CPU has to reset CCCR.ASM. 0 No Message RAM access failure occurred 1 Message RAM access failure occurred"]
    #[inline(always)]
    pub fn mraf(&self) -> MrafR {
        MrafR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Timeout Occurred 0 No timeout 1 Timeout reached"]
    #[inline(always)]
    pub fn too(&self) -> TooR {
        TooR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Message Stored to Dedicated Rx Buffer. The flag is set whenever a received message has been stored into a dedicated Rx Buffer. 0 No Rx Buffer updated 1 At least one received message stored into an Rx Buffer"]
    #[inline(always)]
    pub fn drx(&self) -> DrxR {
        DrxR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 21 - Bit Error Uncorrected. Message RAM bit error detected, uncorrected. This bit is set when a double bit error is detected by the ECC aggregator attached to the Message RAM. An uncorrected Message RAM bit error sets CCCR.INIT to '1'. This is done to avoid transmission of corrupted data. 0 No bit error detected when reading from Message RAM 1 Bit error detected, uncorrected (e.g. parity logic)"]
    #[inline(always)]
    pub fn beu(&self) -> BeuR {
        BeuR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Error Logging Overflow 0 CAN Error Logging Counter did not overflow 1 Overflow of CAN Error Logging Counter occurred"]
    #[inline(always)]
    pub fn elo(&self) -> EloR {
        EloR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Error Passive 0 Error_Passive status unchanged 1 Error_Passive status changed"]
    #[inline(always)]
    pub fn ep(&self) -> EpR {
        EpR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Warning Status 0 Error_Warning status unchanged 1 Error_Warning status changed"]
    #[inline(always)]
    pub fn ew(&self) -> EwR {
        EwR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Bus_Off Status 0 Bus_Off status unchanged 1 Bus_Off status changed"]
    #[inline(always)]
    pub fn bo(&self) -> BoR {
        BoR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Watchdog Interrupt 0 No Message RAM Watchdog event occurred 1 Message RAM Watchdog event due to missing READY"]
    #[inline(always)]
    pub fn wdi(&self) -> WdiR {
        WdiR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Protocol Error in Arbitration Phase (Nominal Bit Time is used) 0 No protocol error in arbitration phase 1 Protocol error in arbitration phase detected (PSR.LEC ? 0,7)"]
    #[inline(always)]
    pub fn pea(&self) -> PeaR {
        PeaR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Protocol Error in Data Phase (Data Bit Time is used) 0 No protocol error in data phase 1 Protocol error in data phase detected (PSR.DLEC ? 0,7)"]
    #[inline(always)]
    pub fn ped(&self) -> PedR {
        PedR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Access to Reserved Address 0 No access to reserved address occurred 1 Access to reserved address occurred"]
    #[inline(always)]
    pub fn ara(&self) -> AraR {
        AraR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Rx FIFO 0 New Message 0 No new message written to Rx FIFO 0 1 New message written to Rx FIFO 0"]
    #[inline(always)]
    #[must_use]
    pub fn rf0n(&mut self) -> Rf0nW<McanIrSpec> {
        Rf0nW::new(self, 0)
    }
    #[doc = "Bit 1 - Rx FIFO 0 Watermark Reached 0 Rx FIFO 0 fill level below watermark 1 Rx FIFO 0 fill level reached watermark"]
    #[inline(always)]
    #[must_use]
    pub fn rf0w(&mut self) -> Rf0wW<McanIrSpec> {
        Rf0wW::new(self, 1)
    }
    #[doc = "Bit 2 - Rx FIFO 0 Full 0 Rx FIFO 0 not full 1 Rx FIFO 0 full"]
    #[inline(always)]
    #[must_use]
    pub fn rf0f(&mut self) -> Rf0fW<McanIrSpec> {
        Rf0fW::new(self, 2)
    }
    #[doc = "Bit 3 - Rx FIFO 0 Message Lost 0 No Rx FIFO 0 message lost 1 Rx FIFO 0 message lost, also set after write attempt to Rx FIFO 0 of size zero"]
    #[inline(always)]
    #[must_use]
    pub fn rf0l(&mut self) -> Rf0lW<McanIrSpec> {
        Rf0lW::new(self, 3)
    }
    #[doc = "Bit 4 - Rx FIFO 1 New Message 0 No new message written to Rx FIFO 1 1 New message written to Rx FIFO 1"]
    #[inline(always)]
    #[must_use]
    pub fn rf1n(&mut self) -> Rf1nW<McanIrSpec> {
        Rf1nW::new(self, 4)
    }
    #[doc = "Bit 5 - Rx FIFO 1 Watermark Reached 0 Rx FIFO 1 fill level below watermark 1 Rx FIFO 1 fill level reached watermark"]
    #[inline(always)]
    #[must_use]
    pub fn rf1w(&mut self) -> Rf1wW<McanIrSpec> {
        Rf1wW::new(self, 5)
    }
    #[doc = "Bit 6 - Rx FIFO 1 Full 0 Rx FIFO 1 not full 1 Rx FIFO 1 full"]
    #[inline(always)]
    #[must_use]
    pub fn rf1f(&mut self) -> Rf1fW<McanIrSpec> {
        Rf1fW::new(self, 6)
    }
    #[doc = "Bit 7 - Rx FIFO 1 Message Lost 0 No Rx FIFO 1 message lost 1 Rx FIFO 1 message lost, also set after write attempt to Rx FIFO 1 of size zero"]
    #[inline(always)]
    #[must_use]
    pub fn rf1l(&mut self) -> Rf1lW<McanIrSpec> {
        Rf1lW::new(self, 7)
    }
    #[doc = "Bit 8 - High Priority Message 0 No high priority message received 1 High priority message received"]
    #[inline(always)]
    #[must_use]
    pub fn hpm(&mut self) -> HpmW<McanIrSpec> {
        HpmW::new(self, 8)
    }
    #[doc = "Bit 9 - Transmission Completed 0 No transmission completed 1 Transmission completed"]
    #[inline(always)]
    #[must_use]
    pub fn tc(&mut self) -> TcW<McanIrSpec> {
        TcW::new(self, 9)
    }
    #[doc = "Bit 10 - Transmission Cancellation Finished 0 No transmission cancellation finished 1 Transmission cancellation finished"]
    #[inline(always)]
    #[must_use]
    pub fn tcf(&mut self) -> TcfW<McanIrSpec> {
        TcfW::new(self, 10)
    }
    #[doc = "Bit 11 - Tx FIFO Empty 0 Tx FIFO non-empty 1 Tx FIFO empty"]
    #[inline(always)]
    #[must_use]
    pub fn tfe(&mut self) -> TfeW<McanIrSpec> {
        TfeW::new(self, 11)
    }
    #[doc = "Bit 12 - Tx Event FIFO New Entry 0 Tx Event FIFO unchanged 1 Tx Handler wrote Tx Event FIFO element"]
    #[inline(always)]
    #[must_use]
    pub fn tefn(&mut self) -> TefnW<McanIrSpec> {
        TefnW::new(self, 12)
    }
    #[doc = "Bit 13 - Tx Event FIFO Watermark Reached 0 Tx Event FIFO fill level below watermark 1 Tx Event FIFO fill level reached watermark"]
    #[inline(always)]
    #[must_use]
    pub fn tefw(&mut self) -> TefwW<McanIrSpec> {
        TefwW::new(self, 13)
    }
    #[doc = "Bit 14 - Tx Event FIFO Full 0 Tx Event FIFO not full 1 Tx Event FIFO full"]
    #[inline(always)]
    #[must_use]
    pub fn teff(&mut self) -> TeffW<McanIrSpec> {
        TeffW::new(self, 14)
    }
    #[doc = "Bit 15 - Tx Event FIFO Element Lost 0 No Tx Event FIFO element lost 1 Tx Event FIFO element lost, also set after write attempt to Tx Event FIFO of size zero"]
    #[inline(always)]
    #[must_use]
    pub fn tefl(&mut self) -> TeflW<McanIrSpec> {
        TeflW::new(self, 15)
    }
    #[doc = "Bit 16 - Timestamp Wraparound 0 No timestamp counter wrap-around 1 Timestamp counter wrapped around"]
    #[inline(always)]
    #[must_use]
    pub fn tsw(&mut self) -> TswW<McanIrSpec> {
        TswW::new(self, 16)
    }
    #[doc = "Bit 17 - Message RAM Access Failure. The flag is set, when the Rx Handler: - has not completed acceptance filtering or storage of an accepted message until the arbitration field of the following message has been received. In this case acceptance filtering or message storage is aborted and the Rx Handler starts processing of the following message. - was not able to write a message to the Message RAM. In this case message storage is aborted. In both cases the FIFO put index is not updated resp. the New Data flag for a dedicated Rx Buffer is not set, a partly stored message is overwritten when the next message is stored to this location. The flag is also set when the Tx Handler was not able to read a message from the Message RAM in time. In this case message transmission is aborted. In case of a Tx Handler access failure the MCAN is switched into Restricted Operation Mode. To leave Restricted Operation Mode, the Host CPU has to reset CCCR.ASM. 0 No Message RAM access failure occurred 1 Message RAM access failure occurred"]
    #[inline(always)]
    #[must_use]
    pub fn mraf(&mut self) -> MrafW<McanIrSpec> {
        MrafW::new(self, 17)
    }
    #[doc = "Bit 18 - Timeout Occurred 0 No timeout 1 Timeout reached"]
    #[inline(always)]
    #[must_use]
    pub fn too(&mut self) -> TooW<McanIrSpec> {
        TooW::new(self, 18)
    }
    #[doc = "Bit 19 - Message Stored to Dedicated Rx Buffer. The flag is set whenever a received message has been stored into a dedicated Rx Buffer. 0 No Rx Buffer updated 1 At least one received message stored into an Rx Buffer"]
    #[inline(always)]
    #[must_use]
    pub fn drx(&mut self) -> DrxW<McanIrSpec> {
        DrxW::new(self, 19)
    }
    #[doc = "Bit 21 - Bit Error Uncorrected. Message RAM bit error detected, uncorrected. This bit is set when a double bit error is detected by the ECC aggregator attached to the Message RAM. An uncorrected Message RAM bit error sets CCCR.INIT to '1'. This is done to avoid transmission of corrupted data. 0 No bit error detected when reading from Message RAM 1 Bit error detected, uncorrected (e.g. parity logic)"]
    #[inline(always)]
    #[must_use]
    pub fn beu(&mut self) -> BeuW<McanIrSpec> {
        BeuW::new(self, 21)
    }
    #[doc = "Bit 22 - Error Logging Overflow 0 CAN Error Logging Counter did not overflow 1 Overflow of CAN Error Logging Counter occurred"]
    #[inline(always)]
    #[must_use]
    pub fn elo(&mut self) -> EloW<McanIrSpec> {
        EloW::new(self, 22)
    }
    #[doc = "Bit 23 - Error Passive 0 Error_Passive status unchanged 1 Error_Passive status changed"]
    #[inline(always)]
    #[must_use]
    pub fn ep(&mut self) -> EpW<McanIrSpec> {
        EpW::new(self, 23)
    }
    #[doc = "Bit 24 - Warning Status 0 Error_Warning status unchanged 1 Error_Warning status changed"]
    #[inline(always)]
    #[must_use]
    pub fn ew(&mut self) -> EwW<McanIrSpec> {
        EwW::new(self, 24)
    }
    #[doc = "Bit 25 - Bus_Off Status 0 Bus_Off status unchanged 1 Bus_Off status changed"]
    #[inline(always)]
    #[must_use]
    pub fn bo(&mut self) -> BoW<McanIrSpec> {
        BoW::new(self, 25)
    }
    #[doc = "Bit 26 - Watchdog Interrupt 0 No Message RAM Watchdog event occurred 1 Message RAM Watchdog event due to missing READY"]
    #[inline(always)]
    #[must_use]
    pub fn wdi(&mut self) -> WdiW<McanIrSpec> {
        WdiW::new(self, 26)
    }
    #[doc = "Bit 27 - Protocol Error in Arbitration Phase (Nominal Bit Time is used) 0 No protocol error in arbitration phase 1 Protocol error in arbitration phase detected (PSR.LEC ? 0,7)"]
    #[inline(always)]
    #[must_use]
    pub fn pea(&mut self) -> PeaW<McanIrSpec> {
        PeaW::new(self, 27)
    }
    #[doc = "Bit 28 - Protocol Error in Data Phase (Data Bit Time is used) 0 No protocol error in data phase 1 Protocol error in data phase detected (PSR.DLEC ? 0,7)"]
    #[inline(always)]
    #[must_use]
    pub fn ped(&mut self) -> PedW<McanIrSpec> {
        PedW::new(self, 28)
    }
    #[doc = "Bit 29 - Access to Reserved Address 0 No access to reserved address occurred 1 Access to reserved address occurred"]
    #[inline(always)]
    #[must_use]
    pub fn ara(&mut self) -> AraW<McanIrSpec> {
        AraW::new(self, 29)
    }
}
#[doc = "The flags are set when one of the listed conditions is detected (edge-sensitive). The flags remain set until the Host clears them. Aflag is cleared by writing a '1' to the corresponding bit position. Writing a '0' has no effect. Ahard reset will clear the register. The configuration of IE controls whether an interrupt is generated. The configuration of ILS controls on which interrupt line an interrupt is signalled.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_ir::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_ir::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanIrSpec;
impl crate::RegisterSpec for McanIrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcan_ir::R`](R) reader structure"]
impl crate::Readable for McanIrSpec {}
#[doc = "`write(|w| ..)` method takes [`mcan_ir::W`](W) writer structure"]
impl crate::Writable for McanIrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCAN_IR to value 0"]
impl crate::Resettable for McanIrSpec {
    const RESET_VALUE: u32 = 0;
}
