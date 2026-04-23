#[doc = "Register `CTL` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `CTL` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "UART Enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uarten {
    #[doc = "1: UART enabled"]
    En = 1,
    #[doc = "0: UART disabled"]
    Dis = 0,
}
impl From<Uarten> for bool {
    #[inline(always)]
    fn from(variant: Uarten) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UARTEN` reader - UART Enable"]
pub type UartenR = crate::BitReader<Uarten>;
impl UartenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Uarten {
        match self.bits {
            true => Uarten::En,
            false => Uarten::Dis,
        }
    }
    #[doc = "UART enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Uarten::En
    }
    #[doc = "UART disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Uarten::Dis
    }
}
#[doc = "Field `UARTEN` writer - UART Enable"]
pub type UartenW<'a, REG> = crate::BitWriter<'a, REG, Uarten>;
impl<'a, REG> UartenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "UART enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Uarten::En)
    }
    #[doc = "UART disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Uarten::Dis)
    }
}
#[doc = "SIR Enable This bit has no effect if UARTEN bit disables the UART.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Siren {
    #[doc = "1: IrDA SIR ENDEC is enabled. Data is transmitted and received via nSIROUT and SIRIN."]
    En = 1,
    #[doc = "0: IrDA SIR ENDEC is disabled"]
    Dis = 0,
}
impl From<Siren> for bool {
    #[inline(always)]
    fn from(variant: Siren) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SIREN` reader - SIR Enable This bit has no effect if UARTEN bit disables the UART."]
pub type SirenR = crate::BitReader<Siren>;
impl SirenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Siren {
        match self.bits {
            true => Siren::En,
            false => Siren::Dis,
        }
    }
    #[doc = "IrDA SIR ENDEC is enabled. Data is transmitted and received via nSIROUT and SIRIN."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Siren::En
    }
    #[doc = "IrDA SIR ENDEC is disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Siren::Dis
    }
}
#[doc = "Field `SIREN` writer - SIR Enable This bit has no effect if UARTEN bit disables the UART."]
pub type SirenW<'a, REG> = crate::BitWriter<'a, REG, Siren>;
impl<'a, REG> SirenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "IrDA SIR ENDEC is enabled. Data is transmitted and received via nSIROUT and SIRIN."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Siren::En)
    }
    #[doc = "IrDA SIR ENDEC is disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Siren::Dis)
    }
}
#[doc = "SIR low power IrDA mode This bit selects the IrDA encoding mode\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sirlp {
    #[doc = "1: Low-level bits are transmitted with a pulse width of 3 times the period of IrLPBaud16(which has a frequency of (UARTCLK frequency)/UARTILP.ILPDVSR), regardless of the selected bit rate. In low-power IrDA mode the UART rejects random noise on the received serial data input by ignoring SIRIN pulses that are less than 3 periods of IrLPBaud16."]
    En = 1,
    #[doc = "0: Low-level bits are transmitted as active high with a 3/16th period width,"]
    Dis = 0,
}
impl From<Sirlp> for bool {
    #[inline(always)]
    fn from(variant: Sirlp) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SIRLP` reader - SIR low power IrDA mode This bit selects the IrDA encoding mode"]
pub type SirlpR = crate::BitReader<Sirlp>;
impl SirlpR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sirlp {
        match self.bits {
            true => Sirlp::En,
            false => Sirlp::Dis,
        }
    }
    #[doc = "Low-level bits are transmitted with a pulse width of 3 times the period of IrLPBaud16(which has a frequency of (UARTCLK frequency)/UARTILP.ILPDVSR), regardless of the selected bit rate. In low-power IrDA mode the UART rejects random noise on the received serial data input by ignoring SIRIN pulses that are less than 3 periods of IrLPBaud16."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Sirlp::En
    }
    #[doc = "Low-level bits are transmitted as active high with a 3/16th period width,"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Sirlp::Dis
    }
}
#[doc = "Field `SIRLP` writer - SIR low power IrDA mode This bit selects the IrDA encoding mode"]
pub type SirlpW<'a, REG> = crate::BitWriter<'a, REG, Sirlp>;
impl<'a, REG> SirlpW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Low-level bits are transmitted with a pulse width of 3 times the period of IrLPBaud16(which has a frequency of (UARTCLK frequency)/UARTILP.ILPDVSR), regardless of the selected bit rate. In low-power IrDA mode the UART rejects random noise on the received serial data input by ignoring SIRIN pulses that are less than 3 periods of IrLPBaud16."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Sirlp::En)
    }
    #[doc = "Low-level bits are transmitted as active high with a 3/16th period width,"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Sirlp::Dis)
    }
}
#[doc = "This is the LIN Mode of operation configuration bit.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Linen {
    #[doc = "1: `1`"]
    En = 1,
    #[doc = "0: `0`"]
    Dis = 0,
}
impl From<Linen> for bool {
    #[inline(always)]
    fn from(variant: Linen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LINEN` reader - This is the LIN Mode of operation configuration bit."]
pub type LinenR = crate::BitReader<Linen>;
impl LinenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Linen {
        match self.bits {
            true => Linen::En,
            false => Linen::Dis,
        }
    }
    #[doc = "`1`"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Linen::En
    }
    #[doc = "`0`"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Linen::Dis
    }
}
#[doc = "Field `LINEN` writer - This is the LIN Mode of operation configuration bit."]
pub type LinenW<'a, REG> = crate::BitWriter<'a, REG, Linen>;
impl<'a, REG> LinenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "`1`"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Linen::En)
    }
    #[doc = "`0`"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Linen::Dis)
    }
}
#[doc = "This configuration bit defines whether we want automatic baud rate detection enabled or not in the LIN mode of operation.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abden {
    #[doc = "1: `1`"]
    En = 1,
    #[doc = "0: `0`"]
    Dis = 0,
}
impl From<Abden> for bool {
    #[inline(always)]
    fn from(variant: Abden) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ABDEN` reader - This configuration bit defines whether we want automatic baud rate detection enabled or not in the LIN mode of operation."]
pub type AbdenR = crate::BitReader<Abden>;
impl AbdenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Abden {
        match self.bits {
            true => Abden::En,
            false => Abden::Dis,
        }
    }
    #[doc = "`1`"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Abden::En
    }
    #[doc = "`0`"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Abden::Dis
    }
}
#[doc = "Field `ABDEN` writer - This configuration bit defines whether we want automatic baud rate detection enabled or not in the LIN mode of operation."]
pub type AbdenW<'a, REG> = crate::BitWriter<'a, REG, Abden>;
impl<'a, REG> AbdenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "`1`"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Abden::En)
    }
    #[doc = "`0`"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Abden::Dis)
    }
}
#[doc = "DORMEN bit is only functionally makes sense for LIN mode of operation. When dormant mode is disabled, break and synch data shall be loaded to RX FIFO and associated interrupt flags shall be set as in normal UART operation. When dormant mode is enabled, break and synch data shall not be loaded to RX FIFO and RX FIFO shall be updated with actual data (PID) only after successful reception of break/synch fields.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dormen {
    #[doc = "1: `1`"]
    En = 1,
    #[doc = "0: `0`"]
    Dis = 0,
}
impl From<Dormen> for bool {
    #[inline(always)]
    fn from(variant: Dormen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DORMEN` reader - DORMEN bit is only functionally makes sense for LIN mode of operation. When dormant mode is disabled, break and synch data shall be loaded to RX FIFO and associated interrupt flags shall be set as in normal UART operation. When dormant mode is enabled, break and synch data shall not be loaded to RX FIFO and RX FIFO shall be updated with actual data (PID) only after successful reception of break/synch fields."]
pub type DormenR = crate::BitReader<Dormen>;
impl DormenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dormen {
        match self.bits {
            true => Dormen::En,
            false => Dormen::Dis,
        }
    }
    #[doc = "`1`"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dormen::En
    }
    #[doc = "`0`"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dormen::Dis
    }
}
#[doc = "Field `DORMEN` writer - DORMEN bit is only functionally makes sense for LIN mode of operation. When dormant mode is disabled, break and synch data shall be loaded to RX FIFO and associated interrupt flags shall be set as in normal UART operation. When dormant mode is enabled, break and synch data shall not be loaded to RX FIFO and RX FIFO shall be updated with actual data (PID) only after successful reception of break/synch fields."]
pub type DormenW<'a, REG> = crate::BitWriter<'a, REG, Dormen>;
impl<'a, REG> DormenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "`1`"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dormen::En)
    }
    #[doc = "`0`"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dormen::Dis)
    }
}
#[doc = "UART FIFO Concatenation Enable Enabling the FIFO concatenation in TX mode resulting in 16 TX buffers.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fcen {
    #[doc = "1: UART FIFO Concatenation enabled"]
    En = 1,
    #[doc = "0: UART FIFO Concatenation disabled"]
    Dis = 0,
}
impl From<Fcen> for bool {
    #[inline(always)]
    fn from(variant: Fcen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FCEN` reader - UART FIFO Concatenation Enable Enabling the FIFO concatenation in TX mode resulting in 16 TX buffers."]
pub type FcenR = crate::BitReader<Fcen>;
impl FcenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fcen {
        match self.bits {
            true => Fcen::En,
            false => Fcen::Dis,
        }
    }
    #[doc = "UART FIFO Concatenation enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fcen::En
    }
    #[doc = "UART FIFO Concatenation disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fcen::Dis
    }
}
#[doc = "Field `FCEN` writer - UART FIFO Concatenation Enable Enabling the FIFO concatenation in TX mode resulting in 16 TX buffers."]
pub type FcenW<'a, REG> = crate::BitWriter<'a, REG, Fcen>;
impl<'a, REG> FcenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "UART FIFO Concatenation enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fcen::En)
    }
    #[doc = "UART FIFO Concatenation disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fcen::Dis)
    }
}
#[doc = "UART Loop Back Enable Enabling the loop-back mode connects the UARTTXD output from the UART to UARTRXD input of the UART.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lbe {
    #[doc = "1: Loop Back enabled"]
    En = 1,
    #[doc = "0: Loop Back disabled"]
    Dis = 0,
}
impl From<Lbe> for bool {
    #[inline(always)]
    fn from(variant: Lbe) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LBE` reader - UART Loop Back Enable Enabling the loop-back mode connects the UARTTXD output from the UART to UARTRXD input of the UART."]
pub type LbeR = crate::BitReader<Lbe>;
impl LbeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lbe {
        match self.bits {
            true => Lbe::En,
            false => Lbe::Dis,
        }
    }
    #[doc = "Loop Back enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lbe::En
    }
    #[doc = "Loop Back disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lbe::Dis
    }
}
#[doc = "Field `LBE` writer - UART Loop Back Enable Enabling the loop-back mode connects the UARTTXD output from the UART to UARTRXD input of the UART."]
pub type LbeW<'a, REG> = crate::BitWriter<'a, REG, Lbe>;
impl<'a, REG> LbeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Loop Back enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lbe::En)
    }
    #[doc = "Loop Back disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lbe::Dis)
    }
}
#[doc = "UART Transmit Enable If the UART is disabled in the middle of transmission, it completes the current character before stopping.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txe {
    #[doc = "1: UART Transmit enabled"]
    En = 1,
    #[doc = "0: UART Transmit disabled"]
    Dis = 0,
}
impl From<Txe> for bool {
    #[inline(always)]
    fn from(variant: Txe) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXE` reader - UART Transmit Enable If the UART is disabled in the middle of transmission, it completes the current character before stopping."]
pub type TxeR = crate::BitReader<Txe>;
impl TxeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txe {
        match self.bits {
            true => Txe::En,
            false => Txe::Dis,
        }
    }
    #[doc = "UART Transmit enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txe::En
    }
    #[doc = "UART Transmit disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txe::Dis
    }
}
#[doc = "Field `TXE` writer - UART Transmit Enable If the UART is disabled in the middle of transmission, it completes the current character before stopping."]
pub type TxeW<'a, REG> = crate::BitWriter<'a, REG, Txe>;
impl<'a, REG> TxeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "UART Transmit enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txe::En)
    }
    #[doc = "UART Transmit disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txe::Dis)
    }
}
#[doc = "UART Receive Enable If the UART is disabled in the middle of reception, it completes the current character before stopping.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxe {
    #[doc = "1: UART Receive enabled"]
    En = 1,
    #[doc = "0: UART Receive disabled"]
    Dis = 0,
}
impl From<Rxe> for bool {
    #[inline(always)]
    fn from(variant: Rxe) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXE` reader - UART Receive Enable If the UART is disabled in the middle of reception, it completes the current character before stopping."]
pub type RxeR = crate::BitReader<Rxe>;
impl RxeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxe {
        match self.bits {
            true => Rxe::En,
            false => Rxe::Dis,
        }
    }
    #[doc = "UART Receive enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rxe::En
    }
    #[doc = "UART Receive disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rxe::Dis
    }
}
#[doc = "Field `RXE` writer - UART Receive Enable If the UART is disabled in the middle of reception, it completes the current character before stopping."]
pub type RxeW<'a, REG> = crate::BitWriter<'a, REG, Rxe>;
impl<'a, REG> RxeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "UART Receive enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rxe::En)
    }
    #[doc = "UART Receive disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rxe::Dis)
    }
}
#[doc = "Field `RTS` reader - Request to Send This bit is the complement of the active-low UART RTS output. That is, when the bit is programmed to a 1 then RTS output on the pins is LOW."]
pub type RtsR = crate::BitReader;
#[doc = "Field `RTS` writer - Request to Send This bit is the complement of the active-low UART RTS output. That is, when the bit is programmed to a 1 then RTS output on the pins is LOW."]
pub type RtsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "RTS hardware flow control enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rtsen {
    #[doc = "1: RTS hardware flow control enabled"]
    En = 1,
    #[doc = "0: RTS hardware flow control disabled"]
    Dis = 0,
}
impl From<Rtsen> for bool {
    #[inline(always)]
    fn from(variant: Rtsen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RTSEN` reader - RTS hardware flow control enable"]
pub type RtsenR = crate::BitReader<Rtsen>;
impl RtsenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rtsen {
        match self.bits {
            true => Rtsen::En,
            false => Rtsen::Dis,
        }
    }
    #[doc = "RTS hardware flow control enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rtsen::En
    }
    #[doc = "RTS hardware flow control disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rtsen::Dis
    }
}
#[doc = "Field `RTSEN` writer - RTS hardware flow control enable"]
pub type RtsenW<'a, REG> = crate::BitWriter<'a, REG, Rtsen>;
impl<'a, REG> RtsenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "RTS hardware flow control enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rtsen::En)
    }
    #[doc = "RTS hardware flow control disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rtsen::Dis)
    }
}
#[doc = "CTS hardware flow control enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctsen {
    #[doc = "1: CTS hardware flow control enabled"]
    En = 1,
    #[doc = "0: CTS hardware flow control disabled"]
    Dis = 0,
}
impl From<Ctsen> for bool {
    #[inline(always)]
    fn from(variant: Ctsen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CTSEN` reader - CTS hardware flow control enable"]
pub type CtsenR = crate::BitReader<Ctsen>;
impl CtsenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ctsen {
        match self.bits {
            true => Ctsen::En,
            false => Ctsen::Dis,
        }
    }
    #[doc = "CTS hardware flow control enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ctsen::En
    }
    #[doc = "CTS hardware flow control disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ctsen::Dis
    }
}
#[doc = "Field `CTSEN` writer - CTS hardware flow control enable"]
pub type CtsenW<'a, REG> = crate::BitWriter<'a, REG, Ctsen>;
impl<'a, REG> CtsenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "CTS hardware flow control enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ctsen::En)
    }
    #[doc = "CTS hardware flow control disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ctsen::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - UART Enable"]
    #[inline(always)]
    pub fn uarten(&self) -> UartenR {
        UartenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - SIR Enable This bit has no effect if UARTEN bit disables the UART."]
    #[inline(always)]
    pub fn siren(&self) -> SirenR {
        SirenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - SIR low power IrDA mode This bit selects the IrDA encoding mode"]
    #[inline(always)]
    pub fn sirlp(&self) -> SirlpR {
        SirlpR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - This is the LIN Mode of operation configuration bit."]
    #[inline(always)]
    pub fn linen(&self) -> LinenR {
        LinenR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - This configuration bit defines whether we want automatic baud rate detection enabled or not in the LIN mode of operation."]
    #[inline(always)]
    pub fn abden(&self) -> AbdenR {
        AbdenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - DORMEN bit is only functionally makes sense for LIN mode of operation. When dormant mode is disabled, break and synch data shall be loaded to RX FIFO and associated interrupt flags shall be set as in normal UART operation. When dormant mode is enabled, break and synch data shall not be loaded to RX FIFO and RX FIFO shall be updated with actual data (PID) only after successful reception of break/synch fields."]
    #[inline(always)]
    pub fn dormen(&self) -> DormenR {
        DormenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - UART FIFO Concatenation Enable Enabling the FIFO concatenation in TX mode resulting in 16 TX buffers."]
    #[inline(always)]
    pub fn fcen(&self) -> FcenR {
        FcenR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - UART Loop Back Enable Enabling the loop-back mode connects the UARTTXD output from the UART to UARTRXD input of the UART."]
    #[inline(always)]
    pub fn lbe(&self) -> LbeR {
        LbeR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - UART Transmit Enable If the UART is disabled in the middle of transmission, it completes the current character before stopping."]
    #[inline(always)]
    pub fn txe(&self) -> TxeR {
        TxeR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - UART Receive Enable If the UART is disabled in the middle of reception, it completes the current character before stopping."]
    #[inline(always)]
    pub fn rxe(&self) -> RxeR {
        RxeR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 11 - Request to Send This bit is the complement of the active-low UART RTS output. That is, when the bit is programmed to a 1 then RTS output on the pins is LOW."]
    #[inline(always)]
    pub fn rts(&self) -> RtsR {
        RtsR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 14 - RTS hardware flow control enable"]
    #[inline(always)]
    pub fn rtsen(&self) -> RtsenR {
        RtsenR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - CTS hardware flow control enable"]
    #[inline(always)]
    pub fn ctsen(&self) -> CtsenR {
        CtsenR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - UART Enable"]
    #[inline(always)]
    #[must_use]
    pub fn uarten(&mut self) -> UartenW<CtlSpec> {
        UartenW::new(self, 0)
    }
    #[doc = "Bit 1 - SIR Enable This bit has no effect if UARTEN bit disables the UART."]
    #[inline(always)]
    #[must_use]
    pub fn siren(&mut self) -> SirenW<CtlSpec> {
        SirenW::new(self, 1)
    }
    #[doc = "Bit 2 - SIR low power IrDA mode This bit selects the IrDA encoding mode"]
    #[inline(always)]
    #[must_use]
    pub fn sirlp(&mut self) -> SirlpW<CtlSpec> {
        SirlpW::new(self, 2)
    }
    #[doc = "Bit 3 - This is the LIN Mode of operation configuration bit."]
    #[inline(always)]
    #[must_use]
    pub fn linen(&mut self) -> LinenW<CtlSpec> {
        LinenW::new(self, 3)
    }
    #[doc = "Bit 4 - This configuration bit defines whether we want automatic baud rate detection enabled or not in the LIN mode of operation."]
    #[inline(always)]
    #[must_use]
    pub fn abden(&mut self) -> AbdenW<CtlSpec> {
        AbdenW::new(self, 4)
    }
    #[doc = "Bit 5 - DORMEN bit is only functionally makes sense for LIN mode of operation. When dormant mode is disabled, break and synch data shall be loaded to RX FIFO and associated interrupt flags shall be set as in normal UART operation. When dormant mode is enabled, break and synch data shall not be loaded to RX FIFO and RX FIFO shall be updated with actual data (PID) only after successful reception of break/synch fields."]
    #[inline(always)]
    #[must_use]
    pub fn dormen(&mut self) -> DormenW<CtlSpec> {
        DormenW::new(self, 5)
    }
    #[doc = "Bit 6 - UART FIFO Concatenation Enable Enabling the FIFO concatenation in TX mode resulting in 16 TX buffers."]
    #[inline(always)]
    #[must_use]
    pub fn fcen(&mut self) -> FcenW<CtlSpec> {
        FcenW::new(self, 6)
    }
    #[doc = "Bit 7 - UART Loop Back Enable Enabling the loop-back mode connects the UARTTXD output from the UART to UARTRXD input of the UART."]
    #[inline(always)]
    #[must_use]
    pub fn lbe(&mut self) -> LbeW<CtlSpec> {
        LbeW::new(self, 7)
    }
    #[doc = "Bit 8 - UART Transmit Enable If the UART is disabled in the middle of transmission, it completes the current character before stopping."]
    #[inline(always)]
    #[must_use]
    pub fn txe(&mut self) -> TxeW<CtlSpec> {
        TxeW::new(self, 8)
    }
    #[doc = "Bit 9 - UART Receive Enable If the UART is disabled in the middle of reception, it completes the current character before stopping."]
    #[inline(always)]
    #[must_use]
    pub fn rxe(&mut self) -> RxeW<CtlSpec> {
        RxeW::new(self, 9)
    }
    #[doc = "Bit 11 - Request to Send This bit is the complement of the active-low UART RTS output. That is, when the bit is programmed to a 1 then RTS output on the pins is LOW."]
    #[inline(always)]
    #[must_use]
    pub fn rts(&mut self) -> RtsW<CtlSpec> {
        RtsW::new(self, 11)
    }
    #[doc = "Bit 14 - RTS hardware flow control enable"]
    #[inline(always)]
    #[must_use]
    pub fn rtsen(&mut self) -> RtsenW<CtlSpec> {
        RtsenW::new(self, 14)
    }
    #[doc = "Bit 15 - CTS hardware flow control enable"]
    #[inline(always)]
    #[must_use]
    pub fn ctsen(&mut self) -> CtsenW<CtlSpec> {
        CtsenW::new(self, 15)
    }
}
#[doc = "Control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CTL to value 0x0300"]
impl crate::Resettable for CtlSpec {
    const RESET_VALUE: u32 = 0x0300;
}
